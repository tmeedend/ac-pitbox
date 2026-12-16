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

-- A DirectWrite font: its name and whether it is bold.
local Font = {}
Font.__index = Font
function Font:weight(w) return setmetatable({ name = self.name, bold = w >= 600 }, Font) end
local DWriteFont = setmetatable({ Weight = { Regular = 400, Medium = 500, SemiBold = 600, Bold = 700 } }, {
  __call = function(_, name) return setmetatable({ name = name, bold = false }, Font) end,
})

-- What a window draws, while `draw` runs it: each `ui` call an item, in
-- order — text and buttons as the game's widgets show them, rectangles and
-- DirectWrite text with their place, size, colour and font. A call the
-- stand-in does not know is kept by name, so a window never looks emptier
-- than it is. `pressing`: the button or checkbox the player presses, or
-- `<slider's label>=<value>`, the slider the player moved and where to.
local drawing, pressing, fonts = nil, nil, {}
local function item(...)
  if drawing then drawing[#drawing + 1] = { ... } end
end
-- About the advance of a character, as a share of its size.
local function measure(s, size)
  local f = fonts[#fonts] or {}
  local share = f.name == 'Consolas' and 0.55 or f.bold and 0.56 or 0.5
  return vec2(#s * size * share, size * 1.2)
end
local UI = {
  KeyIndex = { H = 72 },
  DWriteFont = DWriteFont,
  text = function(s) item('text', tostring(s)) end,
  button = function(s)
    item('button', tostring(s))
    return s == pressing
  end,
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
  drawRectFilled = function(a, b, c) item('rect', a.x, a.y, b.x, b.y, css(c)) end,
  dwriteDrawText = function(s, size, at, c)
    local f = fonts[#fonts] or {}
    item('dtext', tostring(s), size, at.x, at.y, css(c), f.name or 'Segoe UI', f.bold and 1 or 0)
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
local function game(path, job, opts)
  local w = {
    sessions = opts.sessions,
    cars = {},
    calls = {},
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
      speedLimitKmh = 80,
      windowWidth = 1920,
      windowHeight = 1080,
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
    getCar = function(i) return w.cars[i] end,
    getSession = function(i) return w.sessions[i + 1] end,
    getDriverName = function(i) return w.cars[i].name end,
    getPatchVersionCode = function() return 3000 end,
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
              s.w, s.h = size.x, size.y
              return self
            end,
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
  script = {}
  -- The app's modules, beside its script, loaded afresh for each game.
  local modules = folderOf(path) .. '?.lua'
  if not package.path:find(modules, 1, true) then package.path = modules .. ';' .. package.path end
  package.loaded.windows, package.loaded.onelap, package.loaded.theme = nil, nil, nil
  dofile(path)

  -- One frame of the game, after `change` set what moved in it.
  function w.frame(change)
    if change then change(w) end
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
    w.frame(function() car.isInPitlane = true end)
    w.frame(function() car.isInPit, car.fuel = true, from end)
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

return { game = game, SessionType = SessionType, draw = draw, manifestWindows = manifestWindows }
