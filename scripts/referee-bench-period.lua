-- The period sanctions (DISC§6.6) on the referee bench: what a season
-- sanctions as its period did, and the player's « Penalties: modern ».
-- Loaded by referee-bench.lua, which passes its helpers.

local B = ...
local case, check, game, race, stand_in, window, opened =
  B.case, B.check, B.game, B.race, B.stand_in, B.window, B.opened
local SessionType = stand_in.SessionType
local qualifying = { { type = SessionType.Qualify } }

-- A jump of `m` metres (3 by default) off the grid, the race then started.
local function jumped(sanctions, stored, m)
  local w = game({ sanctions = sanctions }, { sessions = race, cars = { {}, {} }, stored = stored })
  w.cars[0].splinePosition = 0.5
  w.frame()
  w.frame(function() w.cars[0].splinePosition = 0.5 + (m or 3) / 5000 end)
  w.frame(function() w.sim.isSessionStarted = true end)
  return w
end

-- How many times the app called the game's `name`.
local function calls(w, name)
  local n = 0
  for _, c in ipairs(w.calls) do
    if c.name == name then n = n + 1 end
  end
  return n
end

-- Car 0 through the pit lane at its top speed, and out.
local function through(w, kmh)
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, kmh end)
  w.frame(function() car.isInPitlane, car.speedKmh = false, 200 end)
end

case('before 1991 a jump start costs a minute at the finish, nothing to serve', function()
  local w = jumped({ jump_start = 'minute_added' })
  check(w.said('Jump start: %+1 min at the finish'), 'the minute said')
  check(#w.events('drive_through', 0) == 0 and #w.events('stop_and_go', 0) == 0, 'nothing called')
end)

case('in the 1990s a jump start is a 10 s stop-and-go, served by a stop that long', function()
  local w = jumped({ jump_start = 'stop_and_go' })
  local called = w.events('stop_and_go', 0)[1]
  check(called and called.seconds == 10 and called.rule == 'jump_start', 'a 10 s stop-and-go for the jump start')
  check(w.said('Stop%-go 10 s: box within 3 laps'), 'the player told')
  local car = w.cars[0]
  w.frame(function() car.isInPitlane = true end)
  w.frame(function() car.isInPit = true end)
  w.wait(10.2)
  w.frame(function() car.isInPit = false end)
  w.frame(function() car.isInPitlane = false end)
  check(#w.events('stop_and_go_served', 0) == 1, 'served, with no mandatory stop in the race')
end)

case('speeding in the pit lane costs what the period gave it', function()
  local function exit(sanctions, kmh)
    local w = game({ sanctions = sanctions }, { sessions = race, cars = { {} } })
    w.start()
    through(w, kmh)
    return w
  end
  local w = exit({ pit_lane_speed = true, pit_lane_penalty = 'stop_and_go' }, 100)
  check(#w.events('stop_and_go', 0) == 1 and #w.events('drive_through', 0) == 0, '1994-2001: a stop-and-go')
  check(w.events('speeding', 0)[1].over_kmh == 20, 'the excess noted')
  local scale = { pit_lane_speed = true, pit_lane_penalty = 'graduated' }
  w = exit(scale, 84)
  check(w.said('Pit lane speeding: %+5 s'), 'under 6 km/h over: 5 s')
  check(#w.events('drive_through', 0) == 0 and #w.events('stop_and_go', 0) == 0, 'nothing to serve')
  check(#exit(scale, 90).events('drive_through', 0) == 1, '6 to 15 over: a drive-through')
  check(#exit(scale, 100).events('stop_and_go', 0) == 1, 'beyond: a stop-and-go')
  check(#exit({ pit_lane_speed = true }, 100).events('drive_through', 0) == 1, 'today: a drive-through')
end)

case('speeding in the pit lane in qualifying is a fine, its amount only where sourced', function()
  local function exit(fine, kmh)
    local w = game({ sanctions = { pit_lane_speed = true, pit_lane_fine = fine } }, { sessions = qualifying, cars = { {} } })
    w.frame()
    through(w, kmh)
    return w
  end
  local w = exit({ per_kmh = 100, max = 1000 }, 83.5)
  check(w.said('Pit lane speeding: €400 fine'), 'per km/h begun')
  check(#w.events('drive_through', 0) == 0, 'no penalty to serve')
  check(exit({ per_kmh = 100, max = 1000 }, 120).said('Pit lane speeding: €1000 fine'), 'at the most 1,000')
  check(exit({ per_kmh = 200 }, 120).said('Pit lane speeding: €8000 fine'), 'no ceiling sourced (2009 to 2013): none applied')
  check(exit({ per_kmh = 250, dollars = true }, 83.5).said('Pit lane speeding: $1000 fine'), 'in dollars in 2008')
  check(exit({}, 100).said('Pit lane speeding: fine$'), 'no amount sourced: no figure')
  local none = game({ sanctions = { pit_lane_speed = true } }, { sessions = qualifying, cars = { {} } })
  none.frame()
  through(none, 120)
  check(not none.said('Pit lane speeding'), 'no fine in the period: nothing said')
end)

-- DISC§6.6: the pace window says the period's sanction, as the alert does.
case('too fast in the pit lane, the pace window says the period\'s sanction', function()
  local function pace(kind, sanctions)
    local w = game({ sessions = { { kind, 4 } }, sanctions = sanctions },
      { sessions = kind == 'race' and race or qualifying, cars = { {} }, windows = true })
    if kind == 'race' then w.start() else w.frame() end
    w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 120 end)
    w.frame()
    return window(windowPace), w
  end
  local texts, w = pace('race', { pit_lane_speed = true, pit_lane_penalty = 'stop_and_go' })
  check(texts:find('Too fast: stop-go 10 s', 1, true) ~= nil, '1998: ' .. texts)
  check(w.said('Speeding in the pit lane: stop%-go 10 s'), 'the alert the same')
  check(pace('race', { pit_lane_speed = true }):find('Too fast: drive-through', 1, true) ~= nil, 'a drive-through')
  -- The 2025 scale: the step of the excess, named at once, and again when it grows.
  local graduated = { pit_lane_speed = true, pit_lane_penalty = 'graduated' }
  texts, w = pace('race', graduated)
  check(texts:find('Too fast: stop-go 10 s', 1, true) ~= nil, '40 km/h over: ' .. texts)
  w = game({ sessions = { { 'race', 4 } }, sanctions = graduated }, { sessions = race, cars = { {} }, windows = true })
  w.start()
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 83 end)
  check(w.said('Speeding in the pit lane: %+5 s'), '3 km/h over: five seconds')
  check(window(windowPace):find('Too fast: +5 s', 1, true) ~= nil, 'the pace window the same: ' .. window(windowPace))
  check(not w.said('Speeding in the pit lane: drive'), 'no more yet')
  w.frame(function() w.cars[0].speedKmh = 90 end)
  check(w.said('Speeding in the pit lane: drive%-through'), '10 over: a drive-through')
  w.frame(function() w.cars[0].speedKmh = 83 end)
  check(window(windowPace):find('Too fast: drive-through', 1, true) ~= nil, 'slowing down gives nothing back')
  texts = pace('qualifying', { pit_lane_speed = true, pit_lane_fine = {} })
  check(texts:find('Too fast: fine', 1, true) ~= nil, 'outside the race: ' .. texts)
end)

case('the pace window shows the pit lane limit in qualifying only where it holds', function()
  local function pace(sanctions)
    local w = game({ sessions = { { 'qualifying', 4 } }, sanctions = sanctions },
      { sessions = qualifying, cars = { {} }, windows = true })
    w.frame()
    w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 60 end)
    w.frame()
    return window(windowPace)
  end
  check(pace({ pit_lane_speed = true, pit_lane_fine = {} }):find('LIMIT 80 KM/H', 1, true) ~= nil, 'a fine: the limit shown')
  check(pace({ pit_lane_speed = true }) == '', 'no fine: no limit outside the race, as before')
  check(pace({}) == '', 'no limit in the period: no window')
end)

case('a penalty unserved three laps after its call shows the black flag', function()
  local w = game({ sanctions = { pit_lane_speed = true, black_flag = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  through(w, 120)
  for lap = 1, 2 do w.frame(function() w.cars[0].lapCount = lap end) end
  check(#w.events('black_flag', 0) == 0, 'two laps on: still time to serve')
  w.frame(function() w.cars[0].lapCount = 3 end)
  local flag = w.events('black_flag', 0)[1]
  check(flag and flag.rule == 'pit_lane_speed', 'three laps on: the black flag')
  check(w.said('Black flag: disqualified, pit lane speed not served'), 'the player told')
  check(#w.calledWith('teleportCarTo', 0) == 1, 'sent back to the box')
  check(calls(w, 'setCarNoInput') == 1, 'held there')
  w.frame(function() w.cars[0].lapCount = 6 end)
  check(#w.events('black_flag', 0) == 1, 'once')
  check(window(windowRace):find('BLACK FLAG: DISQUALIFIED', 1, true) ~= nil, 'race control says it')
  -- Out: judged no more, nothing said about it.
  local before = #package.loaded.windows.said
  through(w, 120)
  w.frame(function() w.cars[0].wheelsOutside = 4 end)
  w.frame(function() w.cars[0].wheelsOutside = 0 end)
  check(#w.events('speeding', 0) == 1 and #w.events('off_track', 0) == 0, 'disqualified: judged no more, the speeding before the flag only')
  check(#package.loaded.windows.said == before, 'nothing said after the flag')
  local late = game({ sanctions = { pit_lane_speed = true, black_flag = true } }, { sessions = race, cars = { {} } })
  late.start()
  through(late, 120)
  late.frame(function() late.cars[0].lapCount, late.cars[0].isRaceFinished = 3, true end)
  check(#late.events('black_flag', 0) == 0, 'the flag first: too late, time at the finish instead')
end)

-- DISC§6.6: 25 s in 2008 for either penalty; today's under « Penalties: modern ».
case('a penalty called too late costs the season\'s time at the finish', function()
  local function finish(sanctions, options)
    sanctions.black_flag = true
    local w = jumped(sanctions, options)
    w.frame(function() w.cars[0].lapCount, w.cars[0].isRaceFinished = 2, true end)
    return w
  end
  local late = { drive_through = 25, stop_and_go = 25 }
  check(finish({ jump_start = 'drive_through', late_penalty = late }).said('%+25 s unserved'), 'a drive-through')
  check(finish({ jump_start = 'stop_and_go', late_penalty = late }).said('%+25 s unserved'), 'a stop-and-go')
  check(finish({ jump_start = 'stop_and_go' }).said('%+30 s unserved'), 'a job without them: 20 s plus its length')
  local modern = finish({ jump_start = 'drive_through', late_penalty = late,
    modern = { jump_start = 'drive_through', pit_lane_speed = false, black_flag_laps = 3 } }, { penalties = 'modern' })
  check(modern.said('%+20 s unserved'), 'modern: today\'s')
end)

case('the laps before the black flag are the season\'s', function()
  local w = game({ sanctions = { pit_lane_speed = true, black_flag = true, black_flag_laps = 2 } },
    { sessions = race, cars = { {}, {} } })
  w.start()
  through(w, 120)
  check(w.said('box within 2 laps'), 'said as called')
  w.frame(function() w.cars[0].lapCount = 1 end)
  check(#w.events('black_flag', 0) == 0, 'one lap on: still time to serve')
  w.frame(function() w.cars[0].lapCount = 2 end)
  check(#w.events('black_flag', 0) == 1, 'two laps on: the black flag')
end)

-- DISC§6.6: the line crossed behind the safety car does not count, where the
-- season says so; under the virtual one from 2016 only.
case('the laps behind the safety car do not count before the black flag, where the season says so', function()
  local function flags(excluded, virtual)
    local w = B.underway({ virtual = virtual }, { { 2, 0.48, 3 }, { 2, 0.5, 2 }, { 2, 0.6, 1 } }, nil,
      { pit_lane_speed = true, black_flag = true, black_flag_laps = 3, black_flag_laps_excluded = excluded })
    through(w, 120)
    if virtual then
      w.frame(function() w.cars[2].speedKmh = 0 end)
      w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
      w.frame()
      check(#w.events('virtual_safety_car', 0) == 1, 'the virtual one is out')
    else
      w.call()
      w.frame()
      check(#w.events('safety_car', 0) == 1, 'the safety car is out')
    end
    local n = {}
    for lap = 3, 5 do
      w.frame(function() w.cars[0].lapCount = lap end)
      n[#n + 1] = #w.events('black_flag', 0)
    end
    return table.concat(n), w
  end
  check(flags(nil) == '001', 'no source: every lap counts')
  local n, w = flags('safety_car')
  check(n == '000', 'behind it: none counts')
  -- The green as the leader ends lap 4: the three laps run from there.
  check(#w.events('green', 0) == 1, 'the race is green again')
  w.frame(function() w.cars[0].lapCount = 6 end)
  check(#w.events('black_flag', 0) == 0, 'two laps under green: still time to serve')
  w.frame(function() w.cars[0].lapCount = 7 end)
  check(#w.events('black_flag', 0) == 1, 'the third: the black flag')
  check(flags('safety_car', true) == '001', 'under the virtual one in 2015: they count')
  check(flags('safety_car_or_virtual', true) == '000', 'from 2016: they do not')
end)

-- DISC§6.6: behind the safety car none is served, where the season says so
-- (FIA, from 2008); a car already in the pit lane as it comes out serves its own.
case('a penalty is not served behind the safety car, where the season says so', function()
  local function out(excluded, before)
    local w = B.underway({}, { { 2, 0.48, 3 }, { 2, 0.5, 2 }, { 2, 0.6, 1 } }, nil,
      { pit_lane_speed = true, black_flag = true, black_flag_laps = 3, black_flag_laps_excluded = excluded })
    through(w, 120)
    if before then before(w) end
    w.call()
    w.frame()
    check(#w.events('safety_car', 0) == 1, 'the safety car is out')
    return w
  end
  local function served(w) return #w.events('drive_through_served', 0) end
  local w = out(nil)
  through(w, 60)
  check(served(w) == 1 and not w.said('No drive%-through'), 'no source: served as before')
  w = out('safety_car')
  check(w.said('No drive%-through under the safety car'), 'told as it comes out')
  through(w, 60)
  check(served(w) == 0, 'a passage behind it serves nothing')
  w.frame(function() w.cars[0].lapCount = 3 end)
  w.frame(function() w.cars[0].lapCount = 4 end)
  w.frame()
  check(#w.events('green', 0) == 1, 'the race is green again')
  check(w.said('Drive%-through: box within 3 laps'), 'the laps left said again')
  through(w, 60)
  check(served(w) == 1, 'served under green')
  w = out('safety_car', function(b) b.frame(function() b.cars[0].isInPitlane, b.cars[0].speedKmh = true, 60 end) end)
  check(not w.said('No drive%-through'), 'already in the pit lane: nothing forbidden')
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(served(w) == 1, 'and served')
end)

case('a stop-and-go neither holds a car the game drives nor is served behind the safety car; it comes in at the green', function()
  local w = B.underway({}, { { 2, 0.5, 2 }, { 2, 0.6, 1 }, { 2, 0.4, 3 } }, nil,
    { pit_lane_speed = true, pit_lane_penalty = 'stop_and_go', black_flag = true, black_flag_laps_excluded = 'safety_car' })
  -- An AI is not penalised for its speed: the player earns it, then gives the
  -- wheel to the autopilot.
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane = false end)
  check(#w.events('stop_and_go', 0) == 1, 'called')
  w.frame(function() car.isAIControlled = true end)
  w.call()
  w.frame()
  local function stop()
    w.frame(function() car.isInPitlane, car.speedKmh = true, 60 end)
    w.frame(function() car.isInPit = true end)
    w.wait(10.6)
    w.frame(function() car.isInPit = false end)
    w.frame(function() car.isInPitlane = false end)
  end
  stop()
  check(#w.calledWith('setAIStopCounter', 0) == 0, 'not held at its box')
  check(#w.events('stop_and_go_served', 0) == 0, 'ten seconds stopped serve nothing')
  local asked = #w.calledWith('setAIPitStopRequest', 0)
  for lap = 3, 5 do w.frame(function() for i = 0, 2 do w.cars[i].lapCount = lap end end) end
  check(#w.events('green', 0) == 1, 'the race is green again')
  check(#w.calledWith('setAIPitStopRequest', 0) == asked + 1, 'called in again, once')
  stop()
  check(#w.events('stop_and_go_served', 0) == 1, 'served under green')
end)

case('with no penalty served in the race, the black flag falls at once, without a countdown', function()
  local w = jumped({ jump_start = 'drive_through', black_flag = true, black_flag_laps = 0 })
  check(w.said('Black flag: disqualified, jump start'), 'the player told')
  check(not w.said('box within') and #w.events('drive_through', 0) == 0, 'nothing to serve')
  local stop = jumped({ jump_start = 'stop_and_go', black_flag = true, black_flag_laps = 0 })
  check(#stop.events('black_flag', 0) == 1 and #stop.events('stop_and_go', 0) == 0, 'a stop-and-go alike')
  local modern = jumped({ jump_start = 'stop_and_go', black_flag = true, black_flag_laps = 0,
    modern = { jump_start = 'drive_through', pit_lane_speed = false, black_flag_laps = 3 } }, { penalties = 'modern' })
  check(modern.said('Drive%-through: box within 3 laps'), 'modern: three laps')
end)

-- DISC§6.6: a player disqualified who drives on anyway (physics refused,
-- or the game not holding the car) ends nothing: the result waits for the
-- first car classified over the line, and nothing more is shown to drive by
-- (seen on the bench: « DQ You » alone, then 5 laps down to 4).
case('a disqualified player who drives on neither ends the race nor gets a pace window', function()
  local w = game({ sessions = { { 'race', 10 } }, sanctions = { pit_lane_speed = true, black_flag = true },
    context = { cars = { { name = 'Me', points = 0, position = 1 }, { name = 'Leader', points = 0, position = 2 } },
      pay = { { places = { 10, 6 }, lap_led = 0 } } } },
    { sessions = race, cars = { {}, { name = 'Leader' } }, windows = true })
  w.start()
  through(w, 120)
  w.frame(function() w.cars[0].lapCount = 3 end)
  check(#w.events('black_flag', 0) == 1, 'flagged')
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 120 end)
  check(window(windowPace) == '', 'in the pit lane: no pace window, no sanction shown')
  w.frame(function() w.cars[0].isInPitlane = false end)
  w.frame(function()
    w.cars[0].racePosition, w.cars[1].racePosition = 1, 2
    w.cars[0].lapCount, w.cars[0].isRaceFinished = 10, true
  end)
  w.wait(5)
  check(window(windowResult) == '', 'the disqualified over the line first: no result yet')
  w.frame(function() w.cars[1].lapCount, w.cars[1].previousLapTimeMs, w.cars[1].isRaceFinished = 10, 90000, true end)
  w.wait(5)
  local sheet = window(windowResult)
  check(sheet:find('Leader', 1, true) and sheet:find('10 LAPS', 1, true), 'the first classified ends it, its laps: ' .. sheet)
  check(sheet:find('Leader', 1, true) < (sheet:find('DQ', 1, true) or 0), 'the player last, disqualified: ' .. sheet)
end)

case('an AI that leaves its stop-and-go unserved is black-flagged and parked', function()
  local w = game({ sanctions = { jump_start = 'stop_and_go', black_flag = true } }, { sessions = race, cars = { {}, {} } })
  w.cars[1].splinePosition = 0.5
  w.frame()
  w.frame(function() w.cars[1].splinePosition = 0.5 + 3 / 5000 end)
  w.frame(function() w.sim.isSessionStarted = true end)
  w.frame(function() w.cars[1].lapCount = 3 end)
  check(#w.events('black_flag', 1) == 1, 'the AI flagged')
  check(calls(w, 'setAINoInput') == 1, 'parked at its box')
  w.nextSession(1, { { type = SessionType.Race, laps = 10 }, { type = SessionType.Race, laps = 10 } }, { {}, {} })
  w.frame()
  check(calls(w, 'setAINoInput') == 2, 'let go at the next session')
end)

case('« Penalties: modern » sanctions as today, noted for the way back', function()
  -- A table each: the app's rules are the job's, which the choice rewrites.
  local function period()
    return { jump_start = 'minute_added', black_flag = true, modern = { jump_start = 'drive_through', pit_lane_speed = false } }
  end
  local w = jumped(period(), { penalties = 'modern' })
  check(#w.events('drive_through', 0) == 1 and not w.said('%+1 min'), 'today: a drive-through')
  local noted = w.events('penalties', 0)[1]
  check(noted and noted.modern == true, 'the choice noted')
  w = jumped(period())
  check(w.said('Jump start: %+1 min at the finish'), 'the period by default')
  noted = w.events('penalties', 0)[1]
  check(noted and noted.modern == false, 'the period noted')
  check(#jumped({ jump_start = 'drive_through' }).events('penalties', 0) == 0, 'nothing to choose: nothing noted')
end)

case('the Penalties setting shows only where the period sanctions apart from today', function()
  local function settings(sanctions)
    game({ sanctions = sanctions }, { sessions = race, cars = { {} }, windows = true }).frame()
    return window(windowSettings)
  end
  check(settings({ modern = { pit_lane_speed = true } }):find('Penalties', 1, true) ~= nil, 'a period: the choice')
  check(settings({}):find('Penalties', 1, true) == nil, 'as today: no choice')
end)

case('before the safety car, an incident or the player shows yellow flags for a lap of the leader', function()
  local w = game({ sanctions = { yellow_flags = true } }, { sessions = race, cars = { {}, {} } })
  w.start()
  local _, buttons = window(windowMain)
  check(buttons:find('Show yellow flags', 1, true) ~= nil and buttons:find('safety car') == nil, 'the button: ' .. buttons)
  window(windowMain, 'Show yellow flags')
  w.frame()
  check(w.said('Yellow flags: slow down, no overtaking'), 'shown at the call')
  check(#w.events('safety_car', 0) == 0, 'no safety car')
  _, buttons = window(windowMain)
  check(buttons:find('Show yellow flags', 1, true) == nil, 'no second call while out')
  w.frame(function() w.cars[0].racePosition, w.cars[0].lapCount = 1, 1 end)
  check(w.said('Track clear'), 'in again a lap of the leader on')
  -- Called with the leader near the line: its crossing is not the lap.
  local near = game({ sanctions = { yellow_flags = true } }, { sessions = race, cars = { {}, {} } })
  near.start()
  near.frame(function() near.cars[0].racePosition, near.cars[1].racePosition, near.cars[0].splinePosition = 1, 2, 0.95 end)
  window(windowMain, 'Show yellow flags')
  near.frame()
  near.frame(function() near.cars[0].lapCount, near.cars[0].splinePosition = 1, 0.0 end)
  check(#near.events('track_clear', 0) == 0, 'the line crossed: not yet')
  near.frame(function() near.cars[0].splinePosition = 0.96 end)
  check(#near.events('track_clear', 0) == 1, 'a whole lap of the leader: clear')

  local stopped = game({ sanctions = { yellow_flags = true } }, { sessions = race, cars = { {}, {} } })
  stopped.start()
  -- Past the time an AI may take to leave its grid slot.
  stopped.frame(function() stopped.cars[1].speedKmh, stopped.sim.currentSessionTime = 0, 40000 end)
  stopped.wait(10.1)
  check(stopped.said('Yellow flags'), 'a car stopped on the track shows them')
  local today = game({ sanctions = { safety_car = {} } }, { sessions = race, cars = { {} } })
  today.start()
  _, buttons = window(windowMain)
  check(buttons:find('yellow', 1, true) == nil, 'with a safety car: its own button only')
end)

-- DISC§6.6: before excursions were counted, a place gained off the track is
-- to give back within a lap of rejoining, or the period's sanction.
case('before 2016 a place gained off the track is to give back, kept it costs the period\'s sanction', function()
  -- Car 0 second behind car 1, out, back on ahead of it; `other` sets car 1
  -- as it was passed.
  local function off(jump_start, other)
    local w = game({ sanctions = { track_gain = true, jump_start = jump_start } }, { sessions = race, cars = { {}, {} } })
    w.start()
    local car, ahead = w.cars[0], w.cars[1]
    w.frame(function()
      car.racePosition, car.splinePosition, car.speedKmh = 2, 0.40, 150
      ahead.racePosition, ahead.splinePosition, ahead.speedKmh = 1, 0.41, 150
    end)
    w.frame(function() car.wheelsOutside = 4 end)
    w.frame(function()
      car.wheelsOutside, car.racePosition, car.splinePosition = 0, 1, 0.42
      ahead.racePosition = 2
      if other then other(ahead) end
    end)
    return w, car, ahead
  end
  local w, car, ahead = off('stop_and_go')
  check(w.said('place gained, give it back'), 'the player told to give it back')
  w.frame(function() car.racePosition, ahead.racePosition = 2, 1 end)
  check(w.said('Place given back') and #w.events('place_kept', 0) == 0, 'given back: nothing')
  w, car = off('stop_and_go')
  w.frame(function() car.lapCount, car.splinePosition = car.lapCount + 1, 0.1 end)
  check(#w.events('place_kept', 0) == 0, 'across the line, the lap not yet done')
  w.frame(function() car.splinePosition = 0.43 end)
  local called = w.events('stop_and_go', 0)[1]
  check(#w.events('place_kept', 0) == 1 and called and called.rule == 'track_limits', 'kept a lap: a stop-and-go')
  w = select(1, off('minute_added'))
  w.frame(function() w.cars[0].lapCount = w.cars[0].lapCount + 2 end)
  check(w.said('%+1 min at the finish'), 'before 1991: the minute')
  check(#w.events('drive_through', 0) == 0 and #w.events('stop_and_go', 0) == 0, 'nothing to serve')
  w = select(1, off('drive_through'))
  w.frame(function() w.cars[0].lapCount = w.cars[0].lapCount + 2 end)
  check(#w.events('drive_through', 0) == 1, '2002-2015: a drive-through')
  w = game({ sanctions = { jump_start = 'stop_and_go' } }, { sessions = race, cars = { {}, {} } })
  w.start()
  w.frame(function() w.cars[0].racePosition = 2 end)
  w.frame(function() w.cars[0].wheelsOutside = 4 end)
  w.frame(function() w.cars[0].wheelsOutside, w.cars[0].racePosition = 0, 1 end)
  check(not w.said('give it back'), 'where track limits are not judged: nothing asked')
end)

-- DISC§6.6: where excursions are counted, a place gained off the track is a
-- fault apart: the excursion counted, the place to give back, kept its time.
case('where excursions are counted, a place kept costs its own time beside the warning', function()
  local function off()
    local w = game({ sanctions = { track_gain = true, track_gain_seconds = 5, jump_start = 'graduated',
      track_limits = { warnings = 3, seconds = 5 } } }, { sessions = race, cars = { {}, {} } })
    w.start()
    local car, ahead = w.cars[0], w.cars[1]
    w.frame(function()
      car.racePosition, car.splinePosition, car.speedKmh = 2, 0.40, 150
      ahead.racePosition, ahead.splinePosition, ahead.speedKmh = 1, 0.41, 150
    end)
    w.frame(function() car.wheelsOutside = 4 end)
    w.frame(function()
      car.wheelsOutside, car.racePosition, car.splinePosition = 0, 1, 0.42
      ahead.racePosition = 2
    end)
    return w, car, ahead
  end
  local w, car, ahead = off()
  check(w.said('Track limits: warning 1 of 3') and w.said('place gained, give it back'), 'counted, and the place asked back')
  w.frame(function() car.racePosition, ahead.racePosition = 2, 1 end)
  check(w.said('Place given back') and #w.events('place_kept', 0) == 0, 'given back: the warning only')
  w, car = off()
  w.frame(function() car.lapCount = car.lapCount + 2 end)
  check(#w.events('place_kept', 0) == 1 and w.said('Place not given back: %+5 s'), 'kept: its own 5 s')
  check(#w.events('drive_through', 0) == 0 and #w.events('stop_and_go', 0) == 0, 'not the jump start\'s')
end)

-- DISC§6.6: a car passed while out that was entering the pit lane, or
-- stopped, is no place gained.
case('a car passed off the track while it pits or stands still is no place to give back', function()
  local function off(other)
    local w = game({ sanctions = { track_gain = true, jump_start = 'stop_and_go' } },
      { sessions = race, cars = { {}, {} } })
    w.start()
    local car, ahead = w.cars[0], w.cars[1]
    w.frame(function()
      car.racePosition, car.speedKmh = 2, 150
      ahead.racePosition, ahead.speedKmh = 1, 150
    end)
    w.frame(function() car.wheelsOutside = 4 end)
    w.frame(function()
      car.wheelsOutside, car.racePosition, ahead.racePosition = 0, 1, 2
      other(ahead)
    end)
    w.frame(function() car.lapCount = car.lapCount + 2 end)
    return w
  end
  local pitting = off(function(c) c.isInPitlane, c.speedKmh = true, 60 end)
  check(not pitting.said('give it back') and #pitting.events('place_kept', 0) == 0, 'into the pit lane: nothing owed')
  local stopped = off(function(c) c.speedKmh = 0 end)
  check(not stopped.said('give it back') and #stopped.events('place_kept', 0) == 0, 'stopped: nothing owed')
end)

-- DISC§6.6: in qualifying the game alone judges the lap, whatever the
-- period: four wheels out where it counts no cut lose nothing.
case('four wheels out without a cut of the game lose no qualifying lap, whatever the period', function()
  for _, sanctions in ipairs({ { track_gain = true }, {} }) do
    local w = game({ sessions = { { 'qualifying', 2 } }, sanctions = sanctions },
      { sessions = { { type = SessionType.Qualify } }, cars = { {} } })
    local car = w.cars[0]
    w.frame(function() car.lapCount = 1 end)
    w.frame(function() car.wheelsOutside = 4 end)
    w.frame(function() car.wheelsOutside = 0 end)
    check(not w.said('Lap invalid'), 'the game\'s cut counter only')
    check(calls(w, 'disableCarCollisions') == 0, 'the game left alone')
  end
end)

-- DISC§6.6, Grand Prix 2002-2019 and from 2020: the jump start's sanction
-- by the lead taken.
case('a jump start takes the heavier sanction of its scale from 5 m of lead', function()
  local function lead(kind, m) return jumped({ jump_start = kind }, nil, m) end
  check(#lead('drive_through_or_stop_and_go', 3).events('drive_through', 0) == 1, '2002-2019, a short lead: a drive-through')
  check(#lead('drive_through_or_stop_and_go', 8).events('stop_and_go', 0) == 1, '2002-2019, a long one: a stop-and-go')
  check(lead('graduated', 3).said('Jump start: %+10 s at the finish'), 'from 2020, a short lead: time')
  check(#lead('graduated', 8).events('drive_through', 0) == 1, 'from 2020, a long one: a drive-through')
  local further = jumped({ jump_start = 'graduated', jump_heavy_m = 10 }, nil, 8)
  check(#further.events('drive_through', 0) == 0 and further.said('%+10 s'), 'the line the data sets')
end)

-- DISC§6.6: a pass under the safety car costs the period's sanction, once a
-- neutralisation however many cars the player passes.
case('passes under the safety car cost one period sanction a neutralisation', function()
  local function two(extra)
    local w = B.underway({}, { { 2, 0.48, 3 }, { 2, 0.5, 2 }, { 2, 0.6, 1 } }, nil, extra)
    w.call()
    w.frame()
    w.frame(function() w.cars[0].splinePosition = 0.51 end)
    w.frame()
    w.frame(function() w.cars[0].splinePosition = 0.61 end)
    w.frame()
    return w
  end
  local w = two({ safety_car_stop_and_go = true })
  local sg = w.events('stop_and_go', 0)
  check(#sg == 1 and sg[1].rule == 'safety_car' and #w.events('drive_through', 0) == 0, '1994-2001: one stop-and-go')
  w = two({})
  check(#w.events('drive_through', 0) == 1, 'after: one drive-through for two cars')
end)

-- DISC§6.6, German touring from 1991: a jump or a pass at the restart
-- behind the safety car disqualifies; earlier under it, a drive-through.
case('where the restart disqualifies, a pass on its lap or a jump shows the black flag', function()
  local dq = { restart_disqualifies = true }
  local function queue()
    local w = B.underway({}, { { 2, 0.49, 2 }, { 2, 0.5, 1 }, { 2, 0.3, 3 } }, nil, dq)
    w.call()
    w.frame()
    return w, w.events('safety_car', 0)[1].green_lap
  end
  local w = queue()
  w.frame(function() w.cars[0].splinePosition = 0.51 end)
  check(#w.events('drive_through', 0) == 1 and #w.events('black_flag', 0) == 0, 'under it: a drive-through')
  local green
  w, green = queue()
  w.frame(function() w.cars[1].lapCount = green - 1 end)
  w.frame(function() w.cars[0].splinePosition = 0.51 end)
  local flag = w.events('black_flag', 0)[1]
  check(flag and flag.rule == 'safety_car' and #w.events('drive_through', 0) == 0, 'on the restart lap: the black flag')
  check(w.said('disqualified, passed at the restart'), 'the player told')
  check(calls(w, 'setCarNoInput') == 1, 'kept at the box')
  local lead = B.underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 } }, nil, dq)
  lead.call()
  lead.frame(function()
    lead.sim.currentSessionTime = lead.sim.currentSessionTime + 60000
    lead.cars[0].lapCount = 5
  end)
  check(lead.said('disqualified, jumped the restart') and #lead.events('black_flag', 0) == 1, 'the leader who ran away: the black flag')
end)

-- DISC§6.6, German touring from 1995: a chicane cut in the race is a 10 s
-- stop-and-go, the excursion it is part of not counted besides.
case('where a cut is punished, the game\'s cut in the race is a stop-and-go, counted once', function()
  local w = game({ sanctions = { cut_stop_and_go = true, track_limits = { warnings = 0, seconds = 5 } } },
    { sessions = race, cars = { {}, {} } })
  w.start()
  local car = w.cars[0]
  w.frame(function() car.wheelsOutside = 4 end)
  w.frame(function() car.lapCutsCount = 1 end)
  w.frame(function() car.wheelsOutside = 0 end)
  local called = w.events('stop_and_go', 0)[1]
  check(called and called.seconds == 10 and called.rule == 'track_limits', 'a 10 s stop-and-go')
  check(not w.said('Track limits: %+5 s'), 'the excursion not counted besides')
  w.frame(function() car.wheelsOutside = 4 end)
  w.frame(function() car.wheelsOutside = 0 end)
  check(w.said('Track limits: %+5 s'), 'a plain excursion still counted')
  local today = game({ sanctions = {} }, { sessions = race, cars = { {}, {} } })
  today.start()
  today.frame(function() today.cars[0].lapCutsCount = 1 end)
  check(#today.events('stop_and_go', 0) == 0, 'elsewhere: nothing')
end)
