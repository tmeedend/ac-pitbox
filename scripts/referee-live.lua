-- The live bench of the Pit Box app (src-tauri/resources/csp/pitbox_referee):
-- the app's own script, run by LuaJIT — CSP's runtime — in the stand-in game
-- of referee-game.lua and the toy race of referee-toy.lua, one frame at a
-- time as the page asks, car 0 driven from the keyboard or a controller.
-- Nothing is recorded: what the page shows is what the script draws now.
--
-- Started by `npm run referee:live` (scripts/referee-live.mjs), which carries
-- the page's commands here and these lines to the page:
--   luajit scripts/referee-live.lua <pitbox_referee.lua> <profiles dir> <state file> <profile id>...
-- What the game keeps between sessions — the app's `ac.storage`, where each
-- of its windows is and whether it is open — is kept in <state file> and
-- read at each race, as CSP does.
-- Commands, one per line on stdin:
--   load <profile id> [<m> <in> <out> <side> [<session> <weekend>]]
--                                           a new session of that profile, on a track of that
--                                           length whose pit lane runs from share <in> of the
--                                           lap to share <out>, on its <side> (1 right, -1 left);
--                                           <weekend> its sessions, `kind:length` comma-separated
--                                           (laps for a race, minutes otherwise), <session> the
--                                           one run, 0-based; without them, a lone race of the
--                                           profile
--   driver live|script                      car 0 driven by the player, or by the script of referee-toy.lua
--   input <throttle> <brake> <steer> <0|1>  0..1, 0..1, -1..1, the pit limiter
--   test <0|1>                              the test mode (a development build of Pit Box)
--   serve <0|1>                             whether the scripted player serves its penalties (0: the
--                                           black flag when they run out)
--   mph <0|1>                               the game's speed unit (Options > General): MPH or KM/H
--   camera car|tv                           the player's car from inside, or a track camera (the race watched)
--   duel                                    the car next to the one followed put within 2 s of it, just
--                                           before the line (a TV duel, which lasts too little to wait for)
--   open <window id> <0|1>                  the player opens or closes a window
--   move <window id> <x> <y>                the player moves one of the app's own windows
--   press <window id> <label>               the player presses a button or a checkbox of a window
--   look <discipline> <season> <points|->   the next loads are of that discipline and season (the
--                                           ruleset's, which choose the windows' look), the race paid
--                                           on its scale ("10,6,4,3,2,1")
--   carry                                   the next load goes on in the same game, as the weekend's
--                                           next session (`Next session`): the app keeps what it knows
--   control <name>                          the player presses one of the app's controls this frame
--                                           (`Pit Box/Hand over`, Ctrl+H)
--   pit <limiter 0|1> <stop 0|1>            car 0 into the pits at the next entry, whoever drives:
--                                           on the limiter or too fast, at its box or straight through
--   fault limits|penalty|gain|speeding|jump a fault of the player, now: four wheels out once; as many
--                                           times as the next one is a time penalty; four wheels out
--                                           past the car ahead; the pit lane too fast at the next
--                                           entry; a jump start (before the start)
--   sync                                    everything again, for a page that just connected
--   tick <frames>                           that many frames of the race, then one report
-- On stdout, one JSON object per line: `hello` once, `idle` (no race yet), `loaded`, `frame`, `error`.

local SCRIPT, DIR, STATE = arg[1], arg[2], arg[3]
local IDS = { select(4, ...) }
local HERE = arg[0]:match('^(.*[/\\])') or ''
local stand_in = dofile(HERE .. 'referee-game.lua')
local toy = dofile(HERE .. 'referee-toy.lua')
local DT = toy.DT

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
-- Whether the scripted player goes in to serve its penalties.
local serve = true
-- The game's camera: the player's car from inside, or a track camera, the
-- race watched (the period TV moments show then).
local camera = 'car'
-- The game's speed unit setting, Options > General: MPH or KM/H.
local mph = false
local press = {}

-- A plain value as a Lua literal, for the state file.
local function literal(v)
  if type(v) == 'table' then
    local keys, parts = {}, {}
    for k in pairs(v) do keys[#keys + 1] = k end
    table.sort(keys, function(a, b) return tostring(a) < tostring(b) end)
    for _, k in ipairs(keys) do parts[#parts + 1] = '[' .. literal(k) .. '] = ' .. literal(v[k]) end
    return '{' .. table.concat(parts, ', ') .. '}'
  end
  return type(v) == 'string' and string.format('%q', v) or tostring(v)
end
-- What the game kept: `stored` (the app's), `places` (its windows), `opened`
-- (the manifest's windows the player opened from the app bar).
local kept = { stored = {}, places = {}, opened = { main = true, test = true } }
do
  local ok, read = pcall(dofile, STATE)
  if ok and type(read) == 'table' then
    for k, v in pairs(read) do kept[k] = v end
  end
end
local opened = kept.opened
local keptText = literal(kept)
-- Written when it changed, as the game keeps it when the player leaves.
local function keep(w)
  kept.stored = w.storage or kept.stored
  -- Merged, never started afresh: right after a `load` the app has reached
  -- none of its windows yet, and two loads with no frame between them (a
  -- setting changed, then Restart) wiped every place, the layout being laid
  -- already: all windows at 0,0 for good.
  for id, s in pairs(w.windows) do kept.places[id] = { open = s.open, x = s.x, y = s.y, w = s.w, h = s.h } end
  local text = literal(kept)
  if text == keptText then return end
  local f = io.open(STATE, 'w')
  if not f then
    out({ type = 'error', message = 'cannot write ' .. STATE })
    return
  end
  f:write('return ', text, '\n')
  f:close()
  keptText = text
end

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
    -- The limiter holds the game's pit lane limit, as AC's does.
    local limit = race.w.sim.speedLimitKmh > 0 and race.w.sim.speedLimitKmh or 80
    return dynamics(race, input.lim and limit / 3.6 or 120 / 3.6) * 3.6
  end,
  -- Out of the box with the throttle, in a timed session.
  leave = function(race)
    return race.autopilot and not race.m[0].ran or input.thr > 0.3
  end,
  -- Into the pit lane when keeping to its side at its entry.
  pits = function(race)
    local auto = race.racing and (race.dtPending > 0 or race.stopDue() or toy.called(race))
      or not race.racing and toy.runDone(race)
    local go = race.autopilot and auto or (not race.autopilot and car.x * race.pit_side > 0.5)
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
      local d = ((o.splinePosition - c.splinePosition + 0.5) % 1 - 0.5) * race.track_m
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
  out({ type = 'loaded', id = p.id, rulesets = p.rulesets, rules = p.rules, laps = race.laps,
    track_m = race.track_m, lane_in = race.lane_in, lane_out = race.lane_out, pit_side = race.pit_side,
    pit_kmh = race.w.sim.speedLimitKmh, session = race.w.sim.currentSessionIndex, kind = race.kind,
    -- The lights: a race's only.
    start_ms = race.racing and toy.START_MS or false, rolling = race.s.rolling_start or false })
end

-- `kind:length,…` as the toy's weekend: laps for a race, minutes otherwise.
local function weekendOf(spec)
  if not spec then return nil end
  local list = {}
  for kind, n in spec:gmatch('([%a_]+):(%d+)') do
    local race = kind == 'race' or kind == 'sprint_race'
    list[#list + 1] = { kind = kind, laps = race and tonumber(n) or nil, minutes = not race and tonumber(n) or nil }
  end
  return #list > 0 and list or nil
end

-- Set by `carry`: the next `load` goes on in the game of the race before.
local carryNext = false
-- The discipline and season of the ruleset the page chose (`look`).
local look = {}

local function load(id, m, lane_in, lane_out, side, session, spec)
  local p = assert(profiles[id], 'no profile ' .. tostring(id))
  -- The same weekend only: another profile is another launch.
  local carry = carryNext and race and race.profile == p and race or nil
  carryNext = false
  local weekend = weekendOf(spec)
  car = { v = 0, x = 0, cool = 0 }
  m, lane_in, lane_out = tonumber(m), tonumber(lane_in), tonumber(lane_out)
  -- The toy enters the pit lane before the line and leaves it after: a lane
  -- that does not cross the line keeps the toy's own.
  if not (lane_in and lane_out and lane_in > 0.5 and lane_out < 0.5) then lane_in, lane_out = nil, nil end
  race = toy.race(SCRIPT, stand_in, p, driver, {
    track_m = m and m > 500 and m or nil, lane_in = lane_in, lane_out = lane_out,
    stored = kept.stored, places = kept.places,
    weekend = weekend, session = weekend and tonumber(session) or nil, carry = carry,
  })
  race.pit_side = tonumber(side) == 1 and 1 or -1
  race.noServe = not serve
  race.job.context.discipline, race.job.context.season = look.discipline, look.season
  -- The race paid as the chosen season pays it (the toy's own scale else).
  if look.points and #look.points > 0 then
    for _, pay in ipairs(race.job.context.pay) do
      if pay.lap_led > 0 then pay.places, pay.lap_led = look.points, 0 end
    end
  end
  race.w.sim.cameraMode = camera == 'tv' and 3 or 0
  race.w.imperial = mph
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
  -- The whole screen's drawing (the manifest's `[UI_CALLBACKS]`), when it changed.
  local tvItems = script.fullscreenTV and stand_in.draw(script.fullscreenTV) or {}
  local tvKey = toy.json(tvItems)
  local tvChanged = tvKey ~= sent.tv and tvItems or nil
  sent.tv = tvKey
  local rows = {}
  for k = seenRows + 1, #race.timeline do
    local r = race.timeline[k]
    local names = {}
    for j, i in ipairs(r.cars) do names[j] = i == 0 and 'player' or tostring(i) end
    rows[#rows + 1] = {
      t = r.t, lap = r.lap, kind = r.kind, text = r.text,
      who = r.cars[1] == 0 and #r.cars == 1 and 'player' or ('AI ' .. table.concat(names, ', ')),
    }
  end
  seenRows = #race.timeline
  local events = w.journal and w.journal.events or {}
  for k = seenEvents + 1, #events do
    local e = events[k]
    if e.kind == 'formation' then phase = 'Formation lap' end
    if e.kind == 'safety_car' then phase = e.reason == 'stage' and 'Caution: stage' or 'Safety car' end
    if e.kind == 'virtual_safety_car' then phase = package.loaded.pacing.virtualName() end
    if e.kind == 'green' then phase = nil end
  end
  seenEvents = #events
  out({
    type = 'frame', t = w.sim.currentSessionTime, started = w.sim.isSessionStarted, lap = w.cars[0].lapCount,
    laps = race.laps, ends_at = race.ends_at or false, finished = race.finished, phase = phase or false,
    autopilot = race.autopilot or false, limiter = input.lim,
    -- What the bench asked for and the toy has not done yet.
    box = race.ask and (race.ask.stop and 'stop' or 'through') or false, offs = race.offs, jump = race.jump and not race.m[0].jumped, driver = mode, cars = cars, windows = changed, rows = rows, tv = tvChanged or false,
  })
end

local commands = {
  load = load,
  duel = function()
    local w = race.w
    local me = w.cars[math.max(w.sim.focusedCar or 0, 0)]
    local ahead, behind
    for i = 0, race.n - 1 do
      local c = w.cars[i]
      if c.racePosition == me.racePosition - 1 then ahead = c end
      if c.racePosition == me.racePosition + 1 then behind = c end
    end
    local other, sign = ahead or behind, ahead and 1 or -1
    if not other then return end
    -- Both before the line, 25 m apart (about half a second at speed).
    local m = w.sim.trackLengthM
    me.splinePosition = 1 - 120 / m
    other.splinePosition = me.splinePosition + sign * 25 / m
  end,
  camera = function(m)
    camera = m == 'tv' and 'tv' or 'car'
    if race then race.w.sim.cameraMode = camera == 'tv' and 3 or 0 end
  end,
  mph = function(v)
    mph = v == '1'
    if race then race.w.imperial = mph end
  end,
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
  serve = function(v)
    serve = v ~= '0'
    if race then race.noServe = not serve end
  end,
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
  pit = function(lim, stop)
    race.ask = { lim = lim ~= '0', stop = stop ~= '0' }
    race.w.cars[0].isRequestingPitStop = race.ask.stop
  end,
  carry = function() carryNext = true end,
  look = function(discipline, season, points)
    local scale = {}
    for p in (points or ''):gmatch('[%d.]+') do scale[#scale + 1] = tonumber(p) end
    look = { discipline = discipline, season = (tonumber(season) or 0) > 0 and tonumber(season) or nil, points = scale }
  end,
  control = function(...) race.w.pressed[table.concat({ ... }, ' ')] = true end,
  fault = function(kind)
    if kind == 'limits' then
      race.offs = race.offs + 1
    elseif kind == 'penalty' then
      local limits = assert(race.s.track_limits, 'no track limits in this race')
      race.offs = race.offs + math.max(1, limits.warnings + 1 - race.excursions - race.offs)
    elseif kind == 'gain' then
      race.offs, race.gain = race.offs + 1, true
    elseif kind == 'speeding' then
      race.ask = { lim = false, stop = false }
    elseif kind == 'jump' then
      assert(race.racing and not race.raceStart, 'a jump start before the start only: Restart first')
      race.jump = true
    else
      error('no fault ' .. tostring(kind))
    end
  end,
  -- A page (re)connected: every window and the whole timeline again.
  sync = function()
    -- No race yet: the page chooses one.
    if not race then return out({ type = 'idle' }) end
    sent, seenRows = {}, 0
    announce()
  end,
  tick = function(n)
    for _ = 1, math.max(1, math.min(600, tonumber(n) or 1)) do
      if race.frames >= race.limit then break end
      -- After the flag the cars stop, but the game goes on running the app
      -- (its windows, the camera switched): so does the bench.
      if race.finished then
        race.w.sim.currentSessionTime = race.w.sim.currentSessionTime + toy.DT * 1000
        script.update(toy.DT)
      else
        race.step()
      end
    end
  end,
}

out({ type = 'hello', profiles = list, windows = windows })
for line in io.lines() do
  local words = {}
  for word in line:gmatch('%S+') do words[#words + 1] = word end
  local name = table.remove(words, 1)
  local command = commands[name]
  if command then
    local ok, err = pcall(command, unpack(words))
    if not ok then
      out({ type = 'error', message = tostring(err) })
    elseif race and name ~= 'input' and name ~= 'driver' then
      local fine, failure = pcall(report)
      if not fine then out({ type = 'error', message = tostring(failure) }) end
      keep(race.w)
    end
  end
end
