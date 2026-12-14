-- The live bench of the Pit Box app (src-tauri/resources/csp/pitbox_referee):
-- the app's own script, run by LuaJIT — CSP's runtime — in the stand-in game
-- of referee-game.lua and the toy race of referee-toy.lua, one frame at a
-- time as the page asks, car 0 driven from the keyboard or a controller.
-- Nothing is recorded: what the page shows is what the script draws now.
--
-- Started by `npm run referee:live` (scripts/referee-live.mjs), which carries
-- the page's commands here and these lines to the page:
--   luajit scripts/referee-live.lua <pitbox_referee.lua> <profiles dir> <profile id>...
-- Commands, one per line on stdin:
--   load <profile id>                       a new race of that profile
--   driver live|script                      car 0 driven by the player, or by the script of referee-toy.lua
--   input <throttle> <brake> <steer> <0|1>  0..1, 0..1, -1..1, the pit limiter
--   test <0|1>                              the test mode (a development build of Pit Box)
--   open <window id> <0|1>                  the player opens or closes a window
--   move <window id> <x> <y>                the player moves one of the app's own windows
--   press <window id> <label>               the player presses a button or a checkbox of a window
--   sync                                    everything again, for a page that just connected
--   tick <frames>                           that many frames of the race, then one report
-- On stdout, one JSON object per line: `hello` once, `loaded`, `frame`, `error`.

local SCRIPT, DIR = arg[1], arg[2]
local IDS = { select(3, ...) }
local HERE = arg[0]:match('^(.*[/\\])') or ''
local stand_in = dofile(HERE .. 'referee-game.lua')
local toy = dofile(HERE .. 'referee-toy.lua')
local DT, TRACK_M = toy.DT, toy.TRACK_M

local WINDOWS = stand_in.manifestWindows(SCRIPT)

local function out(t)
  io.write(toy.json(t), '\n')
  io.flush()
end

local profiles, list = {}, {}
for _, id in ipairs(IDS) do
  local p = dofile(DIR .. '/' .. id .. '.lua')
  profiles[id] = p
  list[#list + 1] = { id = p.id, rulesets = p.rulesets, rules = p.rules }
end
local windows = {}
for k, def in ipairs(WINDOWS) do windows[k] = { id = def.id, name = def.title, w = def.w, h = def.h } end

-- The player's controls, and the windows of the manifest the player has open
-- (the app opens its own itself).
local input = { thr = 0, brk = 0, steer = 0, lim = false }
local mode, test = 'live', false
local opened = { main = true, test = true }
local press = {}

-- Where AI `i` runs across the track, -1 to 1: where the app puts it, else
-- its own line, left, middle or right, so that the player can pass.
local function aiX(race, i)
  return race.m[i].file or ((i % 3) - 1) * 0.55
end

-- Car 0 under the player's hands: its speed, m/s, and where it runs across
-- the track, -1 to 1 from edge to edge; past an edge, its wheels are off.
local car
local function dynamics(race, top)
  -- The toy may ask twice in a frame (entering the pit lane): once moved.
  if car.frame == race.frames then return car.v end
  car.frame = race.frames
  local a = input.thr * 7 * math.max(0, 1 - (car.v / math.max(top, 1)) ^ 2) - input.brk * 14 - 0.4
  car.v = car.v + a * DT
  -- Above the limit (off the track, the limiter on): slowed down to it.
  if car.v > top then car.v = math.max(top, car.v - 12 * DT) end
  car.v = math.max(0, car.v)
  car.x = car.x + input.steer * DT * 1.2 * math.min(1, car.v / 15)
  return car.v
end
local live = {
  -- On the grid, the throttle moves the car: a jump start.
  creep = function(race)
    if race.autopilot then return 0 end
    return input.thr > 0.3 and input.thr * 4 * DT or 0
  end,
  speed = function(race, base)
    if race.autopilot then
      car.x, car.v = 0, toy.follow(race, base)
      return car.v
    end
    return dynamics(race, math.abs(car.x) > 1 and math.min(base * 1.25, 25) or base * 1.25)
  end,
  lane = function(race)
    if race.autopilot then return toy.LANE_KMH end
    return dynamics(race, input.lim and toy.LANE_KMH / 3.6 or 120 / 3.6) * 3.6
  end,
  -- Into the pit lane when keeping to the left at its entry.
  pits = function(race)
    local go = race.autopilot and (race.dtPending > 0 or race.stopDue()) or (not race.autopilot and car.x < -0.5)
    if go then car.x = 0 end
    return go
  end,
  -- Wheels off past an edge; a touch with the car just ahead, across the
  -- track where it runs, at most every second and a half.
  incidents = function(race)
    local w = race.w
    local c = w.cars[0]
    if c.isInPit then car.v = 0 end
    if race.autopilot or c.isInPitlane then return end
    if math.abs(car.x) > 1 then c.wheelsOutside = 4 end
    car.cool = math.max(0, car.cool - DT)
    if car.cool > 0 then return end
    for j = 1, race.n - 1 do
      local o = w.cars[j]
      local d = ((o.splinePosition - c.splinePosition + 0.5) % 1 - 0.5) * TRACK_M
      -- Only into a car ahead: AC's AI brakes for the player, it does not
      -- run into it from behind.
      if not o.isInPitlane and d > 0 and d < 4.5 and math.abs(car.x - aiX(race, j)) < 0.35 then
        c.collidedWith, c.collisionDepth = j + 1, 0.05
        o.collidedWith, o.collisionDepth = 1, 0.05
        car.v = math.min(car.v, o.speedKmh / 3.6 * 0.85)
        car.cool = 1.5
        return
      end
    end
  end,
}
-- Who drives may change during the race: the toy asks this one each time.
local driver = setmetatable({}, {
  __index = function(_, name) return (mode == 'script' and toy.scripted or live)[name] end,
})

local race, seenRows, seenEvents, phase, sent = nil, 0, 0, nil, {}

-- The race the page shows: its profile and rules.
local function announce()
  local p = race.profile
  out({ type = 'loaded', id = p.id, rulesets = p.rulesets, rules = p.rules, laps = race.laps })
end

local function load(id)
  local p = assert(profiles[id], 'no profile ' .. tostring(id))
  car = { v = 0, x = 0, cool = 0 }
  race = toy.race(SCRIPT, stand_in, p, driver)
  seenRows, seenEvents, phase, sent, press = 0, 0, nil, {}, {}
  announce()
end

-- What a window draws now, the test mode on or off, a pending press given.
local function drawn(def)
  race.job.test = test or nil
  local items = stand_in.draw(def.fn, press[def.id])
  race.job.test = nil
  press[def.id] = nil
  return items
end

local function report()
  local w = race.w
  local cars = {}
  for i = 0, race.n - 1 do
    local c = w.cars[i]
    cars[#cars + 1] = {
      p = c.lapCount + c.splinePosition,
      x = i == 0 and car.x or aiX(race, i),
      v = c.speedKmh,
      lane = c.isInPitlane,
      pos = c.racePosition,
    }
  end
  -- The windows whose drawing changed since the last report. A window CSP
  -- does not show is not run, as in the game.
  local changed = {}
  for _, def in ipairs(WINDOWS) do
    local place = w.windows[def.id]
    local shown = place and place.open or (not place and opened[def.id])
    local entry = {
      own = place ~= nil, open = shown and true or false,
      x = place and place.x, y = place and place.y, w = place and place.w or def.w, h = place and place.h or def.h,
      items = shown and drawn(def) or {},
    }
    local key = toy.json(entry)
    if key ~= sent[def.id] then
      sent[def.id] = key
      changed[def.id] = entry
    end
  end
  local rows = {}
  for k = seenRows + 1, #race.timeline do
    local r = race.timeline[k]
    local names = {}
    for j, i in ipairs(r.cars) do names[j] = i == 0 and 'player' or tostring(i) end
    rows[#rows + 1] = {
      t = r.t, lap = r.lap, kind = r.kind, text = r.text, banner = r.banner, overlap = r.overlap,
      who = r.cars[1] == 0 and #r.cars == 1 and 'player' or ('AI ' .. table.concat(names, ', ')),
    }
  end
  seenRows = #race.timeline
  local events = w.journal and w.journal.events or {}
  for k = seenEvents + 1, #events do
    local e = events[k]
    if e.kind == 'formation' then phase = 'Formation lap' end
    if e.kind == 'safety_car' then phase = e.reason == 'stage' and 'Caution: stage' or 'Safety car' end
    if e.kind == 'green' then phase = nil end
  end
  seenEvents = #events
  out({
    type = 'frame', t = w.sim.currentSessionTime, started = w.sim.isSessionStarted, lap = w.cars[0].lapCount,
    laps = race.laps, finished = race.finished, phase = phase or false, autopilot = race.autopilot or false,
    limiter = input.lim, driver = mode, cars = cars, windows = changed, rows = rows,
  })
end

local commands = {
  load = function(id) load(id) end,
  driver = function(m)
    mode = m == 'script' and 'script' or 'live'
    -- Taken over at the speed it runs, in the middle of the track.
    if race then car.v, car.x = race.w.cars[0].speedKmh / 3.6, 0 end
  end,
  input = function(thr, brk, steer, lim)
    input.thr, input.brk = tonumber(thr) or 0, tonumber(brk) or 0
    input.steer, input.lim = tonumber(steer) or 0, lim == '1'
  end,
  test = function(v) test = v == '1' end,
  open = function(id, v)
    local place = race and race.w.windows[id]
    -- The player closing one of the app's own windows, as in CSP's app bar.
    if place then place.open = v == '1' else opened[id] = v == '1' end
  end,
  move = function(id, x, y)
    local place = race and race.w.windows[id]
    if place then place.x, place.y = tonumber(x) or place.x, tonumber(y) or place.y end
  end,
  press = function(id, ...) press[id] = table.concat({ ... }, ' ') end,
  -- A page (re)connected: every window and the whole timeline again.
  sync = function()
    sent, seenRows = {}, 0
    announce()
  end,
  tick = function(n)
    for _ = 1, math.max(1, math.min(600, tonumber(n) or 1)) do
      if race.finished or race.frames >= race.limit then break end
      race.step()
    end
  end,
}

out({ type = 'hello', profiles = list, windows = windows, track_m = TRACK_M,
  lane_in = toy.LANE_IN, lane_out = toy.LANE_OUT })
load(IDS[1])
report()
for line in io.lines() do
  local words = {}
  for word in line:gmatch('%S+') do words[#words + 1] = word end
  local name = table.remove(words, 1)
  local command = commands[name]
  if command then
    local ok, err = pcall(command, unpack(words))
    if not ok then
      out({ type = 'error', message = tostring(err) })
    elseif name ~= 'input' and name ~= 'driver' then
      local fine, failure = pcall(report)
      if not fine then out({ type = 'error', message = tostring(failure) }) end
    end
  end
end
