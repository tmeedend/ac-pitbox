-- A stand-in for the parts of the CSP API the Pit Box app calls
-- (src-tauri/resources/csp/pitbox_referee), shared by its bench
-- (referee-bench.lua) and its simulated race (referee-race.lua).
--
-- `game(path, job, opts)` builds a game — its sessions, its cars, what the
-- script asked of it — and runs the app's script at `path` in it. With
-- `opts.windows`, the game lists the manifest's windows to the app, which
-- opens and places them itself (`w.windows`). `draw(fn, press)` runs a
-- window's function and returns what it drew.

local SessionType = { Practice = 1, Qualify = 2, Race = 3 }

-- CSP's vectors and colours, as far as the app uses them.
local V = {}
V.__index = V
function vec2(x, y) return setmetatable({ x = x or 0, y = y or 0 }, V) end
V.__add = function(a, b) return vec2(a.x + b.x, a.y + b.y) end
V.__sub = function(a, b) return vec2(a.x - b.x, a.y - b.y) end
V.__mul = function(a, b)
  if type(a) == 'number' then return vec2(a * b.x, a * b.y) end
  if type(b) == 'number' then return vec2(a.x * b, a.y * b) end
  return vec2(a.x * b.x, a.y * b.y)
end
V.__div = function(a, b) return vec2(a.x / b, a.y / b) end
function rgbm(r, g, b, m) return { r = r, g = g, b = b, mult = m } end

-- A colour as CSS, once per colour: the app draws the same few each frame.
local cssOf = setmetatable({}, { __mode = 'k' })
local function css(c)
  local s = cssOf[c]
  if not s then
    s = string.format('rgba(%d,%d,%d,%.2f)', c.r * 255 + 0.5, c.g * 255 + 0.5, c.b * 255 + 0.5, c.mult or 1)
    cssOf[c] = s
  end
  return s
end

-- A DirectWrite font: its name and its weight.
local Font = {}
Font.__index = Font
function Font:weight(w) return setmetatable({ name = self.name, wt = w }, Font) end
local DWriteFont = setmetatable({ Weight = { Regular = 400, Medium = 500, SemiBold = 600, Bold = 700 } }, {
  __call = function(_, name) return setmetatable({ name = name, wt = 400 }, Font) end,
})

-- What a window draws, while `draw` runs it: each `ui` call an item, in
-- order — text and buttons as the game's widgets show them, rectangles and
-- DirectWrite text with their place, size, colour and font. A call the
-- stand-in does not know is kept by name, so a window never looks emptier
-- than it is. `pressing`: the button or checkbox the player presses, or
-- `<slider's label>=<value>`, the slider the player moved and where to.
local drawing, pressing, fonts = nil, nil, {}
-- The collapsible blocks the player opened, by label: closed at first.
local unfolded = {}
local function item(...)
  if drawing then drawing[#drawing + 1] = { ... } end
end
-- The advances of a TrueType font's characters, a share of its size, read
-- from the file (`head`, `hhea`, `cmap` format 4, `hmtx`): the app's own
-- fonts measure here as DirectWrite measures them, kerning aside, so that
-- what is drawn character by character lands where the page draws it.
local function advances(path)
  local file = io.open(path, 'rb')
  if not file then return nil end
  local d = file:read('*a')
  file:close()
  local function u16(at) return d:byte(at + 1) * 256 + d:byte(at + 2) end
  local function u32(at) return u16(at) * 65536 + u16(at + 2) end
  local tables = {}
  for k = 0, u16(4) - 1 do tables[d:sub(13 + 16 * k, 16 + 16 * k)] = u32(20 + 16 * k) end
  local em, metrics = u16(tables.head + 18), u16(tables.hhea + 34)
  local cmap, sub = tables.cmap, nil
  for k = 0, u16(cmap + 2) - 1 do
    local at = cmap + u32(cmap + 8 + 8 * k)
    if u16(at) == 4 then sub = at end
  end
  local segs = u16(sub + 6) / 2
  local ends, starts, deltas, ranges = sub + 14, sub + 16 + 2 * segs, sub + 16 + 4 * segs, sub + 16 + 6 * segs
  local out = {}
  for code = 32, 126 do
    local glyph = 0
    for k = 0, segs - 1 do
      if code <= u16(ends + 2 * k) then
        if code >= u16(starts + 2 * k) then
          local range = u16(ranges + 2 * k)
          if range == 0 then
            glyph = (code + u16(deltas + 2 * k)) % 65536
          else
            local g = u16(ranges + 2 * k + range + 2 * (code - u16(starts + 2 * k)))
            glyph = g ~= 0 and (g + u16(deltas + 2 * k)) % 65536 or 0
          end
        end
        break
      end
    end
    out[string.char(code)] = u16(tables.hmtx + 4 * math.min(glyph, metrics - 1)) / em
  end
  return out
end

-- The app's fonts by name and weight (`fonts/`, beside its script).
local FONT_FILES = {
  ['Barlow:400'] = 'Barlow-Regular.ttf', ['Barlow:600'] = 'Barlow-SemiBold.ttf',
  ['Barlow Condensed:600'] = 'BarlowCondensed-SemiBold.ttf', ['Barlow Condensed:700'] = 'BarlowCondensed-Bold.ttf',
}
local fontDir, read = nil, {}
local function advancesOf(f)
  local file = fontDir and FONT_FILES[(f.name or '') .. ':' .. (f.wt or 400)]
  if not file then return nil end
  if read[file] == nil then read[file] = advances(fontDir .. file) or false end
  return read[file] or nil
end

-- The advance of a text: from the font's file for the app's own fonts,
-- else about a share of its size per character.
local function measure(s, size)
  local f = fonts[#fonts] or {}
  local adv = advancesOf(f)
  if adv then
    local w = 0
    for ch in s:gmatch('.') do w = w + (adv[ch] or 0.5) end
    return vec2(w * size, size * 1.2)
  end
  local bold = (f.wt or 400) >= 600
  local share = f.name == 'Consolas' and 0.55 or bold and 0.56 or 0.5
  return vec2(#s * size * share, size * 1.2)
end
local UI = {
  KeyIndex = { C = 67, H = 72, R = 82 },
  DWriteFont = DWriteFont,
  text = function(s) item('text', tostring(s)) end,
  button = function(s)
    item('button', tostring(s))
    return s == pressing
  end,
  -- A press on its label folds or unfolds it; its content runs unfolded only.
  treeNode = function(label, content)
    if label == pressing then unfolded[label] = not unfolded[label] end
    item('tree', tostring(label), unfolded[label] and 1 or 0)
    if unfolded[label] then content() end
  end,
  sameLine = function() item('same') end,
  slider = function(label, value, min, max)
    item('slider', tostring(label), value, min, max)
    local name, moved = (pressing or ''):match('^(.*)=(%-?[%d.]+)$')
    if name == tostring(label) then return tonumber(moved), true end
    return value, false
  end,
  checkbox = function(label, value)
    item('checkbox', tostring(label), value and 1 or 0)
    return label == pressing
  end,
  radioButton = function(label, checked)
    item('radio', tostring(label), checked and 1 or 0)
    return label == pressing
  end,
  drawRectFilled = function(a, b, c, rounding) item('rect', a.x, a.y, b.x, b.y, css(c), rounding or 0) end,
  -- An outline: its rounding and the thickness of its line.
  drawRect = function(a, b, c, rounding, _, thickness)
    item('outline', a.x, a.y, b.x, b.y, css(c), rounding or 0, thickness or 1)
  end,
  drawQuadFilled = function(p1, p2, p3, p4, c) item('quad', p1.x, p1.y, p2.x, p2.y, p3.x, p3.y, p4.x, p4.y, css(c)) end,
  dwriteDrawText = function(s, size, at, c)
    local f = fonts[#fonts] or {}
    item('dtext', tostring(s), size, at.x, at.y, css(c), f.name or 'Segoe UI', f.wt or 400)
  end,
  measureDWriteText = measure,
  pushDWriteFont = function(f) fonts[#fonts + 1] = f end,
  popDWriteFont = function() fonts[#fonts] = nil end,
}
local function draw(fn, press)
  drawing, pressing, fonts = {}, press, {}
  local items = drawing
  local ok, err = pcall(type(fn) == 'string' and _G[fn] or fn)
  drawing, pressing = nil, nil
  assert(ok, err)
  return items
end

local function folderOf(path)
  return path:match('^(.*[/\\])') or ''
end

-- The windows of the app's manifest: `{ id, title, fn, w, h }`, in its order.
local function manifestWindows(path)
  local list, section = {}, nil
  local file = assert(io.open(folderOf(path) .. 'manifest.ini', 'r'))
  for line in file:lines() do
    if line:match('^%[WINDOW_') then
      section = {}
      list[#list + 1] = section
    elseif line:match('^%[') then
      section = nil
    elseif section then
      local key, value = line:match('^([%u_]+)%s*=%s*(.-)%s*$')
      if key == 'ID' then section.id = value end
      if key == 'NAME' then section.title = value end
      if key == 'FUNCTION_MAIN' then section.fn = value end
      if key == 'FLAGS' then section.flags = value end
      if key == 'SIZE' then
        local w, h = value:match('(%d+)%s*,%s*(%d+)')
        section.w, section.h = tonumber(w), tonumber(h)
      end
    end
  end
  file:close()
  return list
end

-- A car as the game has it at the start of a session.
local function newCar(i, c)
  return {
    index = i - 1,
    isConnected = true,
    fuel = c.fuel or 50,
    maxFuel = c.maxFuel or 100,
    -- Zero until the game has measured a lap.
    fuelPerLap = c.fuelPerLap or 0,
    -- `KM_PER_LITER` of its `fuel_cons.ini`; absent, the car has no such file.
    kmPerLitre = c.kmPerLitre,
    wearCurve = c.wearCurve,
    -- The names of its tyre sets, short and long: `{ 'S', 'Soft' }` each.
    tyres = c.tyres or { { 'M', 'Medium' } },
    gear = 1,
    isAIGoingToPits = false,
    -- The player's, on autopilot.
    isAIControlled = i > 1 or c.autopilot == true,
    drsPresent = false,
    drsAvailable = false,
    mgukDelivery = 0,
    mgukDeliveryCount = c.mguk or 0,
    aiLevel = c.aiLevel or 0.9,
    name = c.name or ('Car ' .. (i - 1)),
    compoundIndex = 0,
    splinePosition = 0,
    wheelsOutside = 0,
    lapCutsCount = 0,
    physicsAvailable = true,
    collidedWith = -1,
    collisionDepth = 0,
    isInPit = false,
    isInPitlane = false,
    lapCount = 0,
    drsActive = false,
    racePosition = i,
    speedKmh = 0,
    previousLapTimeMs = 0,
    bestLapTimeMs = 0,
    isRaceFinished = false,
    wheels = { [0] = { tyreVirtualKM = 10 }, { tyreVirtualKM = 10 }, { tyreVirtualKM = 10 }, { tyreVirtualKM = 10 } },
  }
end

-- A stand-in game: its session, its cars, and what the script asked of it.
-- `cars` are 0-based by index, as the game's.
-- What the module gives the benches; `everSaid`: each message of the games
-- before the current one, with its level.
local M = { everSaid = {} }

local function game(path, job, opts)
  local w = {
    sessions = opts.sessions,
    cars = {},
    calls = {},
    -- What the app wrote in CSP's log.
    log = {},
    messages = {},
    journal = nil,
    sim = {
      carsCount = #opts.cars,
      currentSessionIndex = opts.session or 0,
      currentSessionTime = 0,
      raceSessionType = SessionType.Practice,
      isSessionStarted = false,
      isReplayActive = false,
      rainWetness = 0,
      trackLengthM = opts.trackLengthM or 5000,
      fuelConsumptionRate = opts.fuelRate or 1,
      speedLimitKmh = 80,
      windowWidth = 1920,
      windowHeight = 1080,
      -- The player's car followed from inside (`ac.CameraMode.Cockpit`);
      -- a bench watching the race sets a track camera.
      cameraMode = 0,
      focusedCar = 0,
    },
    -- The game's handle on each of the app's windows, by id: whether it is
    -- open, where, at what size. Only with `opts.windows`: without, the app
    -- finds none, as in a game where CSP has not listed them yet.
    windows = {},
    -- The app's controls (`ac.ControlButton`) the player presses this
    -- frame, by name; a frame is what the bench makes of it.
    pressed = {},
  }
  for i, c in ipairs(opts.cars) do w.cars[i - 1] = newCar(i, c) end
  local function session()
    return w.sessions[w.sim.currentSessionIndex + 1]
  end
  w.sim.raceSessionType = session().type

  local function record(name, ...)
    w.calls[#w.calls + 1] = { name = name, args = { ... } }
  end
  physics = setmetatable({
    allowed = function() return opts.physics ~= false end,
    -- The game's effect, for the frames after.
    setCarFuel = function(i, litres)
      record('setCarFuel', i, litres)
      w.cars[i].fuel = litres
    end,
    setAITyres = function(i, set)
      record('setAITyres', i, set)
      if not w.tyresRefused then w.cars[i].compoundIndex = set end
    end,
    teleportCarTo = function(i, to)
      record('teleportCarTo', i, to)
      if to == 'PIT' then w.cars[i].isInPitlane = true end
    end,
  }, { __index = function(_, name) return function(...) record(name, ...) end end })
  ac = {
    FolderID = { ACDocuments = 1 },
    SessionType = SessionType,
    PenaltyType = { MandatoryPits = 1 },
    SpawnSet = { Pits = 'PIT' },
    getFolder = function() return 'documents' end,
    getSim = function() return w.sim end,
    -- The game's own speed unit (Options > General): `opts.imperial`, MPH.
    getUI = function() return { useImperialUnits = w.imperial or opts.imperial == true } end,
    getCar = function(i) return w.cars[i] end,
    getSession = function(i) return w.sessions[i + 1] end,
    getDriverName = function(i) return w.cars[i].name end,
    -- The game's fallbacks: a number of its own, Italy.
    getDriverNumber = function(i) return w.cars[i] and (w.cars[i].number or i + 1) or 0 end,
    getDriverNationCode = function(i) return w.cars[i] and (w.cars[i].nation or 'ITA') end,
    getTrackName = function() return opts.trackName or '' end,
    -- A straight track: enough for a place and a direction.
    trackProgressToWorldCoordinate = function(at)
      local V = {}
      V.__index = { normalize = function(v) return setmetatable({ x = v.x > 0 and 1 or -1 }, V) end }
      V.__sub = function(a, b) return setmetatable({ x = a.x - b.x }, V) end
      V.__mul = function(v, k) return setmetatable({ x = v.x * k }, V) end
      return setmetatable({ x = at * w.sim.trackLengthM }, V)
    end,
    getTyresName = function(i, k)
      local car = w.cars[i]
      if k and k >= 0 then return car and car.tyres[k + 1] and car.tyres[k + 1][1] end
      return car and (car.tyre or 'M')
    end,
    getTyresLongName = function(i, k)
      local t = w.cars[i] and w.cars[i].tyres[k + 1]
      return t and t[2] .. ' (' .. t[1] .. ')'
    end,
    INIConfig = {
      carData = function(i)
        return {
          get = function(_, _, _, default) return w.cars[i].kmPerLitre or default end,
          -- `wearCurve`: the percent of grip of a tyre by its kilometres.
          tryGetLut = function()
            local curve = w.cars[i].wearCurve
            return curve and { get = function(_, km) return curve(km) end }
          end,
        }
      end,
    },
    getMGUKDeliveryName = function(_, k) return 'Program ' .. k end,
    log = function(text) w.log[#w.log + 1] = text end,
    getDriverTeam = function(i) return w.cars[i] and (w.cars[i].team or '') end,
    getCarID = function(i) return w.cars[i] and 'a_car' end,
    getPatchVersionCode = function() return 3000 end,
    getPatchVersion = function() return '0.3.0' end,
    getTrackFullID = function() return 'a_track' end,
    setMessage = function(_, text) w.messages[#w.messages + 1] = text end,
    -- Kept by the game between sessions; here, for this game only.
    storage = function(defaults)
      local t = {}
      for k, v in pairs(defaults) do t[k] = v end
      -- What the player's game kept from an earlier version of the app.
      for k, v in pairs(opts.stored or {}) do t[k] = v end
      -- For a bench that keeps it between its races, as the game does.
      w.storage = t
      return t
    end,
    getAppWindows = function()
      local list = {}
      for _, def in ipairs(opts.windows and manifestWindows(path) or {}) do
        list[#list + 1] = { title = def.title, name = 'IMGUI_LUA_pitbox_referee_' .. def.id }
      end
      return list
    end,
    setWindowSizeConstraints = function(id, _, most)
      if w.windows[id] then w.windows[id].most = most end
    end,
    accessAppWindow = function(name)
      local id = name:match('_([%w]+)$')
      for _, def in ipairs(manifestWindows(path)) do
        if def.id == id then
          -- Where the game kept it from an earlier session (`opts.places`).
          local kept = opts.places and opts.places[id]
          local s = w.windows[id]
            or (kept and { open = kept.open, x = kept.x, y = kept.y, w = kept.w, h = kept.h })
            or { open = false, x = 0, y = 0, w = def.w, h = def.h }
          w.windows[id] = s
          return {
            visible = function() return s.open end,
            setVisible = function(self, v)
              record('setVisible', id, v ~= false)
              s.open = v ~= false
              return self
            end,
            move = function(self, at)
              s.x, s.y = at.x, at.y
              return self
            end,
            resize = function(self, size)
              -- The game caps a FIXED_SIZE window at its manifest's size
              -- until its limits are moved, and brings it back to it each
              -- frame (`w.frame`, both seen in the game).
              local most = s.most or vec2(def.w, def.h)
              s.w, s.h = math.min(size.x, most.x), math.min(size.y, most.y)
              return self
            end,
            position = function() return vec2(s.x, s.y) end,
            size = function() return vec2(s.w, s.h) end,
          }
        end
      end
      return nil
    end,
    warn = function(text) error('the app warned: ' .. text) end,
    onRelease = function() end,
    ControlButton = function(name) return { pressed = function() return w.pressed[name] == true end } end,
  }
  ui = setmetatable({}, {
    __index = function(_, name)
      return UI[name] or function() item('other', 'ui.' .. name) end
    end,
  })
  -- The job is handed over as it is: the bench reads no JSON.
  JSON = {
    parse = function() return job end,
    stringify = function(t) return t end,
  }
  io.load = function() return 'job' end
  io.save = function(_, data)
    w.journal = data
    return true
  end
  script, unfolded = {}, {}
  -- The app's modules, beside its script, loaded afresh for each game.
  fontDir = folderOf(path) .. 'fonts/'
  local modules = folderOf(path) .. '?.lua'
  if not package.path:find(modules, 1, true) then package.path = modules .. ';' .. package.path end
  -- What the game before said is kept for the checks over every message
  -- (`M.everSaid`) before its modules go.
  for _, m in ipairs(package.loaded.windows and package.loaded.windows.said or {}) do M.everSaid[m.text] = m.level end
  for _, name in ipairs({ 'windows', 'alerts', 'layout', 'onelap', 'pacing', 'probes', 'tyres', 'stops', 'fuel', 'relays', 'theme', 'paint', 'tv', 'tvmodern',
    'timing', 'strip', 'lexicon' }) do
    package.loaded[name] = nil
  end
  dofile(path)

  local fixed = {}
  for _, def in ipairs(manifestWindows(path)) do
    if (def.flags or ''):find('FIXED_SIZE', 1, true) then fixed[#fixed + 1] = def end
  end
  -- One frame of the game, after `change` set what moved in it.
  function w.frame(change)
    if change then change(w) end
    for _, def in ipairs(fixed) do
      local s = w.windows[def.id]
      if s then s.w, s.h, s.most = def.w, def.h, nil end
    end
    script.update(0.016)
    w.sim.currentSessionTime = w.sim.currentSessionTime + 16
  end
  -- `seconds` of the game, at its frame rate.
  function w.wait(seconds)
    for _ = 1, math.ceil(seconds * 1000 / 16) do w.frame() end
  end
  -- The race started: one frame on the grid, one off it.
  function w.start()
    w.frame()
    w.frame(function() w.sim.isSessionStarted = true end)
  end
  -- A stop of car `i` that takes it from `from` to `to` litres.
  function w.stop(i, from, to)
    local car = w.cars[i]
    w.frame(function() car.isInPitlane, car.fuel = true, from end)
    w.frame(function() car.isInPit = true end)
    w.frame(function() car.fuel = to end)
    w.frame(function() car.isInPit = false end)
    w.frame(function() car.isInPitlane = false end)
  end
  -- A stop of car `i` at lap `lap` that changes its first `tyres` tyres.
  function w.tyreStop(i, lap, tyres)
    local car = w.cars[i]
    car.lapCount = lap
    w.frame(function() car.isInPitlane = true end)
    w.frame(function() car.isInPit = true end)
    w.frame(function()
      for k = 0, tyres - 1 do car.wheels[k].tyreVirtualKM = 0 end
    end)
    w.frame(function() car.isInPit = false end)
    w.frame(function() car.isInPitlane = false end)
  end
  function w.calledWith(name, i)
    local found = {}
    for _, c in ipairs(w.calls) do
      if c.name == name and c.args[1] == i then found[#found + 1] = c.args[2] end
    end
    return found
  end
  -- The game's next session, the script still loaded as CSP keeps it: the
  -- cars back at their start, what the app said and noted kept.
  function w.nextSession(index, sessions, cars)
    w.sessions, w.pressed = sessions, {}
    local sim = w.sim
    sim.currentSessionIndex, sim.currentSessionTime, sim.isSessionStarted = index, 0, false
    sim.carsCount, sim.sessionTimeLeft = #cars, nil
    sim.raceSessionType = session().type
    for i, c in ipairs(cars) do w.cars[i - 1] = newCar(i, c) end
  end
  -- Whether the app told the player, whichever window or banner showed it.
  function w.said(pattern)
    for _, m in ipairs(package.loaded.windows.said) do
      if m.text:find(pattern) then return true end
    end
    return false
  end
  function w.events(kind, i)
    local found = {}
    for _, e in ipairs(w.journal and w.journal.events or {}) do
      if e.kind == kind and e.car == i then found[#found + 1] = e end
    end
    return found
  end
  return w
end

-- The width of a text drawn in a font given by name and weight, as the
-- stand-in measures it.
local function textWidth(text, size, name, weight)
  fonts[#fonts + 1] = { name = name, wt = weight }
  local w = measure(text, size).x
  fonts[#fonts] = nil
  return w
end

M.game, M.SessionType, M.draw = game, SessionType, draw
M.manifestWindows, M.textWidth = manifestWindows, textWidth
return M
