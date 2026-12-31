-- Bench of the Pit Box app (src-tauri/resources/csp/pitbox_referee): runs
-- the app's script outside the game, against a stand-in for the parts of the
-- CSP API it calls, to check what it decides — the fuel it lets a car take,
-- who it seats in qualifying (DISC§11.3, DISC§12.2, DISC§12.3).
--
-- What it cannot say is what the game does with those decisions: whether
-- `physics.overrideAIRequestedFuel` takes an amount or a level, whether a
-- fuel set at the pit exit holds. That is for the trial in the game.
--
-- Run by `npm run test:lua` (scripts/test-lua.mjs), with LuaJIT 2.1, the
-- version CSP runs: luajit scripts/referee-bench.lua <pitbox_referee.lua>

local SCRIPT = arg[1] or 'src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua'

-- The stand-in game, next to this file.
local stand_in = dofile((arg[0]:match('^(.*[/\\])') or '') .. 'referee-game.lua')
local SessionType = stand_in.SessionType
local function game(job, opts)
  return stand_in.game(SCRIPT, job, opts)
end

-- The bench's own assertions: each says what was expected.
local failures, passed = 0, 0
local current = '?'
local function check(ok, what)
  if ok then
    passed = passed + 1
  else
    failures = failures + 1
    print(('FAIL %s: %s'):format(current, what))
  end
end
local function same(list, expected, what)
  local ok = #list == #expected
  for k = 1, #expected do ok = ok and math.abs(list[k] - expected[k]) < 1e-6 end
  local shown = {}
  for k, v in ipairs(list) do shown[k] = tostring(v) end
  check(ok, ('%s (got {%s})'):format(what, table.concat(shown, ', ')))
end
local function case(name, body)
  current = name
  local ok, err = pcall(body)
  if not ok then
    failures = failures + 1
    print(('FAIL %s: %s'):format(name, err))
  end
end

local race = { { type = SessionType.Race, laps = 10 } }
-- What CSP documents to lift an AI's top speed.
local FREE = 1e9

-- DISC§12.3: 0.6 L/km over 10 laps of 5 km is 30 L for the race, start
-- fuel included, and 0.005 refuels/km is one refuel (rounded, at least one).
case('the allocation counts the start fuel and the refuels', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6, refuels_per_km = 0.005 } } } },
    { sessions = race, cars = { { fuel = 20 } } })
  w.start()
  check(w.said('10 L left, 1 refuel'), 'the player told 10 L and one refuel left')
  same(w.calledWith('setCarFuel', 0), {}, 'a start fuel within the allocation is kept')
  w.stop(0, 5, 12)
  same(w.calledWith('setCarFuel', 0), {}, 'a refuel within the allocation is kept')
  check(w.said('3 L left, 0 refuel'), 'what is left after the refuel')
  w.stop(0, 3, 8)
  same(w.calledWith('setCarFuel', 0), { 3 }, 'no refuel left: the fuel put back')
  check(w.said('no refuel left'), 'the player told why')
  local stops = w.events('pit_stop', 0)
  check(#stops == 2 and stops[2].fuel_after == 3 and stops[2].reverted, 'the journal keeps what the car left with')
end)

case('fuel beyond the allocation is put back, the rest kept', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6 } } } }, { sessions = race, cars = { { fuel = 20 } } })
  w.start()
  w.stop(0, 4, 20)
  same(w.calledWith('setCarFuel', 0), { 14 }, '10 L were left: 4 + 10')
  local stop = w.events('pit_stop', 0)[1]
  check(stop.fuel_after == 14 and not stop.reverted, 'a refuel cut short still refuelled')
  w.stop(0, 2, 10)
  same(w.calledWith('setCarFuel', 0), { 14, 2 }, 'nothing left: all of it put back')
end)

case('a start fuel above the allocation is cut', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6 } } } }, { sessions = race, cars = { { fuel = 45 } } })
  w.start()
  same(w.calledWith('setCarFuel', 0), { 30 }, 'cut to the 30 L of the race')
  check(w.said('start fuel cut'), 'the player told')
end)

-- An AI asks for its fuel plus what is left; nothing once it is spent.
case('an AI asks for no more than its allocation', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6 }, { per_km = 0.6 } } } },
    { sessions = race, cars = { { fuel = 10 }, { fuel = 20 } } })
  w.start()
  same(w.calledWith('overrideAIRequestedFuel', 1), { 30 }, 'its 20 L plus the 10 L left')
  same(w.calledWith('overrideAIRequestedFuel', 0), {}, 'the player is never asked for')
  w.stop(1, 5, 25)
  same(w.calledWith('setCarFuel', 1), { 15 }, 'the AI took 20 L, 10 were left')
  same(w.calledWith('overrideAIRequestedFuel', 1), { 30, 0 }, 'spent: it asks for nothing')
end)

-- A 24 h's allocation is a whole amount: it holds in a race on time too.
case('a whole allocation needs no distance', function()
  local w = game({ sanctions = { fuel = { { litres = 100 } } } },
    { sessions = { { type = SessionType.Race, laps = 0 } }, cars = { { fuel = 60 } } })
  w.start()
  check(w.said('40 L left'), 'the 100 L less the 60 L of the start')
end)

case('an allocation by km holds nothing in a race on time', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6 } } } },
    { sessions = { { type = SessionType.Race, laps = 0 } }, cars = { { fuel = 60 } } })
  w.start()
  w.stop(0, 5, 60)
  check(#w.calls == 0 and #w.messages == 0, 'no distance: nothing held, nothing said')
end)

case('a car without an allocation is not held', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6 } } } },
    { sessions = race, cars = { { fuel = 20 }, { fuel = 90 } } })
  w.start()
  w.stop(1, 5, 90)
  same(w.calledWith('setCarFuel', 1), {}, 'the second car has none')
end)

case('without physics the allocation is noted, never applied', function()
  local w = game({ sanctions = { fuel = { { per_km = 0.6 } } } },
    { sessions = race, cars = { { fuel = 45 } }, physics = false })
  w.start()
  w.stop(0, 5, 40)
  same(w.calledWith('setCarFuel', 0), {}, 'nothing set')
  check(#w.events('fuel_allocation', 0) == 1, 'the allocation noted')
end)

-- DISC§6: ten laps of 5 km at 2.5 km/L, twice the consumption, 10 % more: 44 L.
-- Seen in the game (Red Bull Ring): AIs given 7 to 9 laps of fuel for 35.
case('without refuelling, an AI starts with the fuel to finish', function()
  local w = game({ sanctions = { refuelling_banned = true } }, { sessions = race, fuelRate = 2, cars = {
    { fuel = 50, kmPerLitre = 2.5 }, { fuel = 12, kmPerLitre = 2.5 }, { fuel = 60, kmPerLitre = 2.5 },
    { fuel = 12, kmPerLitre = 2.5, maxFuel = 40 }, { fuel = 12 } } })
  w.start()
  w.frame()
  same(w.calledWith('setCarFuel', 1), { 44 }, 'filled for the race, once')
  same(w.calledWith('setAILapsToComplete', 1), { 11 }, 'not called in by the game')
  same(w.calledWith('setCarFuel', 2), {}, 'more than enough: left as it is')
  same(w.calledWith('setCarFuel', 3), { 40 }, 'no more than its tank')
  same(w.calledWith('setCarFuel', 4), {}, 'consumption unknown: the fuel of the game')
  same(w.calledWith('setAILapsToComplete', 4), {}, 'and its stops')
  same(w.calledWith('setCarFuel', 0), {}, 'the player fills their own tank')
  check(#w.messages == 0, 'and has enough: nothing said')
  w.stop(1, 20, 44)
  same(w.calledWith('setCarFuel', 1), { 44, 20 }, 'fuel added at a stop still put back')
  same(w.calledWith('setAILapsToComplete', 1), { 11, 11 }, 'the game counts anew from a stop: told again')
end)

case('without refuelling, the player short of fuel is told before the start', function()
  local w = game({ sanctions = { refuelling_banned = true } },
    { sessions = race, cars = { { fuel = 15, kmPerLitre = 2.5 } } })
  local function told()
    local n = 0
    for _, m in ipairs(package.loaded.windows.said) do
      if m.text == 'No refuelling: 15 L on board, at least 22 L to finish' then n = n + 1 end
    end
    return n
  end
  w.sim.isInMainMenu = true
  w.frame()
  check(told() == 0, 'not in the game\'s menu: no app shows there (seen in the game)')
  w.sim.isInMainMenu = false
  w.frame()
  w.frame()
  check(told() == 1, 'on the grid, once')
  w.start()
  w.wait(1)
  check(told() == 1, 'not in the race: too late')
end)

-- Grand Prix 1986: 195 L a car, and no refuelling.
case('without refuelling, an AI is filled no further than its allocation', function()
  local w = game({ sanctions = { refuelling_banned = true, fuel = { { litres = 30 }, { litres = 30 }, { litres = 30 } } } },
    { sessions = race, cars = {
      { fuel = 30, kmPerLitre = 2.5 }, { fuel = 12, kmPerLitre = 2.5 }, { fuel = 40, kmPerLitre = 2.5, maxFuel = 60 } } })
  w.start()
  same(w.calledWith('setCarFuel', 1), { 22 }, 'enough to finish, within it')
  same(w.calledWith('setCarFuel', 2), { 30 }, 'over it: cut, not filled again')
  local thirsty = game({ sanctions = { refuelling_banned = true, fuel = { { litres = 15 }, { litres = 15 } } } },
    { sessions = race, cars = { { fuel = 15, kmPerLitre = 2.5 }, { fuel = 12, kmPerLitre = 2.5 } } })
  thirsty.start()
  same(thirsty.calledWith('setCarFuel', 1), { 15 }, 'not enough to finish: the allocation, no more')
end)

case('fuel to finish is nobody else\'s business', function()
  local cars = { { fuel = 5, kmPerLitre = 2.5 }, { fuel = 5, kmPerLitre = 2.5 } }
  local allowed = game({ sanctions = {} }, { sessions = race, cars = cars })
  allowed.start()
  check(#allowed.calls == 0 and #allowed.messages == 0, 'refuelling allowed: the game\'s fuel')
  local timed = game({ sanctions = { refuelling_banned = true } },
    { sessions = { { type = SessionType.Race, laps = 0 } }, cars = cars })
  timed.start()
  check(#timed.calls == 0 and #timed.messages == 0, 'a race on time: no distance to fill for')
end)

-- DISC§11.3, DISC§12.2: in a qualifying, `drivers` names the driver a class
-- imposes (0-based), -1 leaves it to the session's rank in the crew.
local crews = {
  { { name = '', human = true }, { name = 'Teammate', ai_level = 82 } },
  { { name = '' }, { name = 'B', ai_level = 80 } },
  { { name = '' }, { name = 'C', ai_level = 85 } },
}
local qualifyings = { { type = SessionType.Qualify }, { type = SessionType.Qualify } }
local function qualifying(teammate, session)
  return game({
    sanctions = {
      crews = crews,
      qualifying = { index_by_session = { 0, 1 }, teammate = teammate, drivers = { 1, 0, -1 } },
    },
  }, { sessions = qualifyings, session = session, cars = { {}, { aiLevel = 0.93 }, { aiLevel = 0.91 } } })
end

case('the imposed teammate qualifies the player car', function()
  local w = qualifying('driven', 0)
  w.frame()
  local autopilot = {}
  for _, c in ipairs(w.calls) do
    if c.name == 'setCarAutopilot' then autopilot[#autopilot + 1] = c.args[1] end
  end
  check(#autopilot == 1 and autopilot[1] == true, 'the AI teammate on autopilot')
  check(w.said('Teammate qualifies on autopilot'), 'the player told who drives')
end)

case('a simulated teammate leaves the car to nobody', function()
  local w = qualifying('simulated', 0)
  w.frame()
  check(w.said('time simulated'), 'the player told the time is simulated')
end)

case('each AI gets the level of the driver who qualifies it', function()
  local w = qualifying('driven', 1)
  w.frame()
  same(w.calledWith('setAILevel', 1), { 0.93 }, 'its own driver, the class imposes it')
  same(w.calledWith('setAILevel', 2), { 0.85 }, 'the second qualifying, the second driver')
end)

-- DISC§6.1: a stop made before the window counts once it closes — the list
-- of those stops is not the excursion flag of the same car.
case('a stop before a window in time is judged when it closes', function()
  local w = game({
    sanctions = {
      mandatory_stop = {
        from_ms = 60000, to_ms = 120000, min_ms = 0, count = 1,
        sanctions = { outside = { type = 'seconds', seconds = 30 } },
      },
    },
  }, { sessions = race, cars = { {} } })
  w.start()
  w.stop(0, 10, 10)
  w.frame(function() w.sim.currentSessionTime = 130000 end)
  w.frame()
  check(w.said('Mandatory stop: %+30 s at the finish'), 'the stop before the window: outside it')
end)

-- DISC§6.1, DISC§13.1: a window in percent of the distance, the car's laps
-- over the race's, and a stop that changes fewer tyres than asked is none.
local function touringStop(cars)
  return game({
    sanctions = {
      mandatory_stop = {
        from_ms = 0, to_ms = 0, min_ms = 0, count = 1, from_percent = 15, to_percent = 70, min_tyres = 2,
        sanctions = { outside = { type = 'seconds', seconds = 30 } },
      },
    },
  }, { sessions = race, cars = cars })
end

case('a stop by distance is noted with its distance and its tyres', function()
  local w = touringStop({ {} })
  w.start()
  w.tyreStop(0, 4, 2)
  local stop = w.events('stop', 0)[1]
  check(stop and stop.distance_permille == 400 and stop.tyres_changed == 2, 'lap 4 of 10, two tyres')
  w.frame(function() w.cars[0].lapCount = 8 end)
  check(#w.events('stop_window_closed', 0) == 1, 'the leader past 70 %: the window closed')
  check(not w.said('at the finish'), 'a stop in the window: no sanction')
end)

case('a stop with too few tyres or out of the window does not count', function()
  local w = touringStop({ {} })
  w.start()
  w.tyreStop(0, 1, 4)
  w.tyreStop(0, 4, 1)
  check(w.said('2 tyres to change, not counted'), 'one tyre: the player told it does not count')
  w.frame(function() w.cars[0].lapCount = 8 end)
  check(w.said('Mandatory stop: %+30 s at the finish'), 'only the stop before 15 % left: outside the window')
end)

case('an AI is called in at its share of the distance', function()
  local w = touringStop({ {}, {} })
  w.start()
  w.frame(function() w.cars[1].lapCount = 1 end)
  check(#w.calledWith('setAIPitStopRequest', 1) == 0, 'lap 1 of 10: before the window')
  w.frame(function() w.cars[1].lapCount = 2 end)
  check(w.calledWith('setAIPitStopRequest', 1)[1] == true, 'lap 2: in the window, called in')
end)

case('a game without tyre kilometres gives the stop the benefit of the doubt', function()
  local w = touringStop({ {} })
  w.cars[0].wheels = nil
  w.start()
  w.cars[0].lapCount = 4
  w.stop(0, 10, 10)
  local stop = w.events('stop', 0)[1]
  check(stop and stop.tyres_changed == nil, 'tyres not counted')
  w.frame(function() w.cars[0].lapCount = 8 end)
  check(not w.said('at the finish'), 'the stop counts')
end)

-- DISC§6.3: a rolling start holds the AI at one pace in two files, then
-- releases them on the line; the player past the car they follow is judged.
local function rolling(cars, physics)
  local w = game({ sanctions = { rolling_start = true, jump_start = 'seconds' } },
    { sessions = race, cars = cars, physics = physics })
  -- Grid order on the formation lap: the pole first, 20 m between rows.
  for i = 0, #cars - 1 do w.cars[i].splinePosition = 0.5 - i * 0.004 end
  return w
end

case('a rolling start paces the AI in two files and releases them on the line', function()
  local w = rolling({ {}, {}, {}, {} })
  w.start()
  check(#w.events('formation', 0) == 1, 'the formation lap noted')
  check(w.said('Formation lap'), 'the player told')
  same(w.calledWith('setAISplineOffset', 1), { 0.5 }, 'the second car on the right file')
  same(w.calledWith('setAISplineOffset', 2), { -0.5 }, 'the third behind the pole, on the left')
  w.frame()
  local outside = w.calledWith('setAITopSpeed', 1)
  check(outside[#outside] == 90, 'the outside pole at the pace: nobody ahead in its file')
  local third = w.calledWith('setAITopSpeed', 2)
  check(third[#third] > 90, 'the third, 40 m behind the pole it follows, faster to close the gap')
  -- The whole field round once, the pole just across the line.
  w.frame(function()
    for i = 0, 3 do w.cars[i].lapCount = 1 end
  end)
  check(#w.events('green', 0) == 1, 'green when the leader crosses the line')
  local released = w.calledWith('setAITopSpeed', 3)
  check(released[#released] == FREE, 'the AI released')
  check(#w.events('jump_start', 0) == 0, 'nobody jumped')
  check(#w.events('jump_start', 1) == 0 and #w.events('jump_start', 3) == 0, 'the AI did not jump')
end)

case('the player past the car they follow before the green jumped the start', function()
  local w = rolling({ {}, {}, {} })
  -- The player starts third, behind the pole (car 1) in the left file.
  w.cars[0].racePosition, w.cars[1].racePosition, w.cars[2].racePosition = 3, 1, 2
  -- Just short of the line, which is at 0 on the spline.
  w.cars[0].splinePosition, w.cars[1].splinePosition, w.cars[2].splinePosition = 0.995, 0.999, 0.997
  w.start()
  w.frame(function()
    w.cars[1].lapCount, w.cars[1].splinePosition = 1, 0.0005
    w.cars[0].lapCount, w.cars[0].splinePosition = 1, 0.001
  end)
  local jump = w.events('jump_start', 0)[1]
  check(jump and jump.distance_m > 2, 'past the pole by 2.5 m as it took the green')
  check(w.said('Jump start'), 'the player told')
end)

-- DISC§6: from 2020 the time a jump start costs, said with it.
case('a graduated jump start says the time it adds, by the lead taken', function()
  local function start(m)
    local w = game({ sanctions = { jump_start = 'graduated' } }, { sessions = race, cars = { {} } })
    w.cars[0].splinePosition = 0.5
    w.frame()
    w.frame(function() w.cars[0].splinePosition = 0.5 + m / 5000 end)
    w.frame(function() w.sim.isSessionStarted = true end)
    return w
  end
  check(start(1).said('Jump start: %+5 s at the finish'), 'under 2 m: 5 s')
  check(start(3).said('Jump start: %+10 s at the finish'), 'beyond: 10 s')
end)

-- Seen in the game: the pole drove the formation lap flat out and their own
-- crossing gave the green to a field still far behind.
case('the player on pole who ran away gets no green: the field does, and it is a jump start', function()
  local w = rolling({ {}, {}, {} })
  w.start()
  -- Round to the line and past it, the field still on the grid.
  for _, at in ipairs({ 0.7, 0.9 }) do w.frame(function() w.cars[0].splinePosition = at end) end
  for _, at in ipairs({ 0.1, 0.3 }) do
    w.frame(function() w.cars[0].lapCount, w.cars[0].splinePosition = 1, at end)
  end
  check(#w.events('green', 0) == 0, 'the pole crossing the line alone gives no green')
  w.frame(function() w.cars[1].lapCount = 1 end)
  check(#w.events('green', 0) == 1, 'green when the first AI crosses the line')
  local jump = w.events('jump_start', 0)[1]
  check(jump and math.abs(jump.distance_m - 3975) < 1, 'away from the field beyond the gap and the margin: '
    .. tostring(jump and jump.distance_m))
  check(#w.events('jump_start', 1) == 0, 'the outside pole, held, did not jump')
end)

-- Seen in the game: a jump of 6 377 m on a 5 753 m track, the lap counter and
-- the spline not starting at the same place.
case('a track whose spline starts past the line adds no lap to the jump', function()
  local w = rolling({ {}, {}, {} })
  w.cars[0].splinePosition, w.cars[1].splinePosition, w.cars[2].splinePosition = 0.975, 0.971, 0.967
  w.start()
  w.frame(function() w.cars[0].lapCount, w.cars[0].splinePosition = 1, 0.995 end)
  w.frame(function() w.cars[1].lapCount, w.cars[1].splinePosition = 1, 0.985 end)
  local jump = w.events('jump_start', 0)[1]
  -- 140 m ahead of the third car (40 m of grid, 100 m driven), less the 65 m allowed.
  check(jump and math.abs(jump.distance_m - 75) < 1, 'the metres really gained: ' .. tostring(jump and jump.distance_m))
end)

case('an AI is not judged at the green: the app holds it', function()
  local w = rolling({ {}, {}, {} })
  w.start()
  -- The third car past the pole it follows, as round a stopped car.
  w.frame(function() w.cars[2].splinePosition = 0.55 end)
  w.frame(function() w.cars[1].lapCount = 1 end)
  check(#w.events('green', 0) == 1, 'the green')
  check(#w.events('jump_start', 2) == 0, 'no jump start for an AI')
end)

case('passing a car stopped on the formation lap is free', function()
  local w = rolling({ {}, {}, {} })
  w.cars[0].racePosition, w.cars[1].racePosition, w.cars[2].racePosition = 3, 1, 2
  w.cars[0].splinePosition, w.cars[1].splinePosition, w.cars[2].splinePosition = 0.492, 0.5, 0.496
  w.start()
  w.frame()
  w.frame(function()
    w.sim.currentSessionTime = w.sim.currentSessionTime + 11000
    w.cars[0].speedKmh, w.cars[2].speedKmh = 90, 90
  end)
  w.frame(function() w.cars[0].splinePosition = 0.52 end)
  w.frame(function() w.cars[2].lapCount = 1 end)
  check(#w.events('green', 0) == 1, 'the green')
  check(#w.events('jump_start', 0) == 0, 'the pole stopped: passing it is no jump')
end)

case('without physics access a rolling start judges nobody', function()
  local w = rolling({ {}, {}, {} }, false)
  w.cars[0].racePosition, w.cars[1].racePosition, w.cars[2].racePosition = 3, 1, 2
  w.cars[0].splinePosition, w.cars[1].splinePosition, w.cars[2].splinePosition = 0.995, 0.999, 0.997
  w.start()
  w.frame(function()
    w.cars[1].lapCount, w.cars[1].splinePosition = 1, 0.0005
    w.cars[0].lapCount, w.cars[0].splinePosition = 1, 0.001
  end)
  check(#w.events('green', 0) == 1, 'the green still given')
  check(#w.events('jump_start', 0) == 0, 'the AI were not held: nobody judged')
end)

-- Seen in the game: the green came while the player drove through the pit
-- lane, and that very passage counted as serving the drive-through.
case('a drive-through called in the pit lane is served by the next passage', function()
  local w = game({ sanctions = { rolling_start = true, jump_start = 'drive_through' } },
    { sessions = race, cars = { {}, {}, {} } })
  for i = 0, 2 do w.cars[i].splinePosition = 0.5 - i * 0.004 end
  w.start()
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].splinePosition = true, 0.6 end)
  w.frame(function()
    for i = 0, 2 do w.cars[i].lapCount = 1 end
  end)
  check(#w.events('drive_through', 0) == 1, 'ahead of the field at the green')
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(#w.events('drive_through_served', 0) == 0, 'not served by the passage it was called in')
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(#w.events('drive_through_served', 0) == 1, 'served by the next one')
end)

-- DISC§6.4: a stage end brings the safety car out, in the default variant
-- when the ruleset has none.
local function cautions(w)
  local found = {}
  for _, e in ipairs(w.events('safety_car', 0)) do
    if e.reason == 'stage' then found[#found + 1] = e end
  end
  return found
end

case('a stage ends under caution, in one file, then restarts', function()
  local w = game({ sanctions = { stages = { 0.3 } } }, { sessions = race, cars = { {}, {} } })
  w.start()
  check(#w.events('formation', 0) == 0, 'a standing start: no formation lap')
  w.frame(function() w.cars[0].lapCount = 2 end)
  check(#cautions(w) == 0, 'lap 2 of 10: before the stage')
  w.frame(function() w.cars[0].lapCount = 3 end)
  check(#cautions(w) == 1, '30 % of 10 laps: caution on lap 3')
  same(w.calledWith('setAISplineOffset', 1), { 0 }, 'one file')
  w.frame(function() w.cars[0].lapCount = 5 end)
  check(#w.events('green', 0) == 1, 'green two laps later')
end)

case('a rolling start counts its formation lap before the stages', function()
  local w = game({ sanctions = { rolling_start = true, stages = { 0.3 } } },
    { sessions = { { type = SessionType.Race, laps = 11 } }, cars = { {} } })
  w.start()
  w.frame(function() w.cars[0].lapCount = 1 end)
  w.frame(function() w.cars[0].lapCount = 3 end)
  check(#cautions(w) == 0, 'lap 3 is only the second racing lap')
  w.frame(function() w.cars[0].lapCount = 4 end)
  check(#cautions(w) == 1, 'formation + 30 % of 10: lap 4')
end)

-- DISC§6.3: the formation lap is not part of the race the stop windows read.
case('a rolling start opens a window in time at the green', function()
  local w = game({
    sanctions = {
      rolling_start = true,
      mandatory_stop = {
        from_ms = 60000, to_ms = 120000, min_ms = 0, count = 1,
        sanctions = { outside = { type = 'seconds', seconds = 30 } },
      },
    },
  }, { sessions = race, cars = { {} } })
  w.start()
  w.frame(function() w.sim.currentSessionTime, w.cars[0].lapCount = 50000, 1 end)
  check(#w.events('green', 0) == 1, 'the green after a 50 s formation lap')
  -- 100 s into the session, 50 s after the green: before the window.
  w.sim.currentSessionTime = 100000
  w.stop(0, 10, 10)
  w.frame(function() w.sim.currentSessionTime = 180000 end)
  w.frame()
  check(w.said('Mandatory stop: %+30 s at the finish'), 'the stop 50 s after the green: outside the window')
end)

-- DISC§6.3: a window that opens before the formation lap is over opens at
-- the green, not during the formation lap (found by `npm run referee:race`).
case('a window opening before the green waits for it', function()
  local w = game({
    sanctions = {
      rolling_start = true,
      mandatory_stop = {
        from_ms = 0, to_ms = 120000, min_ms = 0, count = 1,
        sanctions = { outside = { type = 'seconds', seconds = 30 } },
      },
    },
  }, { sessions = race, cars = { {}, {} } })
  w.start()
  w.frame(function() w.sim.currentSessionTime = 90000 end)
  check(#w.calledWith('setAIPitStopRequest', 1) == 0, 'no AI called in during the formation lap')
  check(not w.said('window open'), 'the player not told during the formation lap')
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 1, 1 end)
  check(#w.events('green', 0) == 1, 'the green')
  w.frame()
  check(#w.calledWith('setAIPitStopRequest', 1) == 1, 'the AI called in at the green')
  check(w.said('window open'), 'the player told at the green')
end)

case('a rolling start leaves its formation lap out of the distance', function()
  local w = game({
    sanctions = {
      rolling_start = true,
      mandatory_stop = {
        from_ms = 0, to_ms = 0, min_ms = 0, count = 1, from_percent = 15, to_percent = 70, min_tyres = 2,
        sanctions = { outside = { type = 'seconds', seconds = 30 } },
      },
    },
  }, { sessions = { { type = SessionType.Race, laps = 11 } }, cars = { {} } })
  w.start()
  w.frame(function() w.cars[0].lapCount = 1 end)
  w.tyreStop(0, 5, 2)
  local stop = w.events('stop', 0)[1]
  check(stop and stop.distance_permille == 400, 'lap 5 of 11 with the formation lap: 4 of 10 racing laps')
end)

-- DISC§6.4: the safety car, after a car stopped on the track or at the
-- player's call. `cars` give each car's lap, place on the lap and position.
-- `more`: the period's sanctions besides (DISC§6.6).
local function underway(variant, cars, physics, more)
  local list = {}
  for k = 1, #cars do list[k] = {} end
  local sanctions = { safety_car = variant }
  for k, v in pairs(more or {}) do sanctions[k] = v end
  local w = game({ sanctions = sanctions }, { sessions = race, cars = list, physics = physics })
  w.start()
  w.frame(function()
    for k, c in ipairs(cars) do
      local car = w.cars[k - 1]
      car.lapCount, car.splinePosition, car.racePosition, car.speedKmh = c[1], c[2], c[3], 150
    end
  end)
  -- The player's call, from the app's window.
  function w.call()
    ui.button = function() return true end
    windowMain()
    ui.button = nil
    w.frame()
  end
  return w
end

case('a car stopped on the track brings the safety car out, until it is clear and one lap more', function()
  local w = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 9000 end)
  check(#w.events('safety_car', 0) == 0, 'not before 10 s stopped')
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 2000 end)
  check(#w.events('stopped', 2) == 1, 'the stop noted')
  local sc = w.events('safety_car', 0)[1]
  check(sc and sc.reason == 'incident' and sc.green_lap == nil, 'out on lap 2, until the track is clear')
  check(w.said('Safety car: lead, hold 90 km/h'), 'the player, leading, told the pace')
  w.frame()
  local second = w.calledWith('setAITopSpeed', 1)
  check(second[#second] > 90, 'the second, 500 m behind the leader, closes up')
  w.frame(function() w.cars[0].lapCount = 6 end)
  check(#w.events('green', 0) == 0 and not w.said('in this lap'), 'still out on lap 6, the car still there')
  w.frame(function() w.cars[2].speedKmh = 100 end)
  w.frame()
  check(w.events('track_clear', 0)[1].green_lap == 8, 'clear: the end of this lap, then one more')
  check(not w.said('in this lap'), 'not said yet')
  w.frame(function() w.cars[0].lapCount = 7 end)
  check(w.said('^Safety car in this lap$') and #w.events('green', 0) == 0, 'the last lap said as it begins')
  w.frame(function() w.cars[0].lapCount = 8 end)
  check(#w.events('green', 0) == 1, 'the restart on lap 8')
  for i = 1, 2 do
    local released = w.calledWith('setAITopSpeed', i)
    check(released[#released] == FREE, 'AI ' .. i .. ' released')
  end
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 20000 end)
  check(#w.events('safety_car', 0) == 1, 'the same stop does not bring it out again')
end)

local function later(w, seconds)
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + seconds * 1000 end)
end

-- DISC§6.4: the marshals take away an AI that stays on the track, or the race
-- would never restart; the player's own car is theirs to move.
case('an AI left on the track is taken away a minute into the safety car', function()
  local w = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  later(w, 50)
  check(#w.calledWith('teleportCarTo', 2) == 0, 'not yet')
  later(w, 11)
  w.frame()
  local out = w.events('retired', 2)[1]
  check(out and out.reason == 'stopped' and #w.calledWith('teleportCarTo', 2) == 1, 'back to its box, out of the race')
  check(#w.events('black_flag', 2) == 0, 'not disqualified')
  check(#w.events('track_clear', 0) == 1, 'the track is clear')
end)

-- Seen in the game (Imola, 2026): AI still crawling long after the restart.
case('every AI is let go at the end, the leader in its box or the session over', function()
  local w = underway({}, { { 2, 0.4, 2 }, { 2, 0.5, 1 }, { 2, 0.3, 3 }, { 2, 0.2, 4 } })
  w.call()
  w.frame()
  -- The leader into its box for good: the next car's laps count.
  w.frame(function() w.cars[1].isInPitlane, w.cars[1].isInPit = true, true end)
  later(w, 60)
  w.frame(function() w.cars[0].lapCount = 3 end)
  w.frame(function() w.cars[0].lapCount = 4 end)
  check(#w.events('green', 0) == 1, 'the restart without the leader')
  for i = 1, 3 do
    local s = w.calledWith('setAITopSpeed', i)
    check(s[#s] == FREE, 'AI ' .. i .. ' let go')
  end
  local before = #w.calledWith('setAITopSpeed', 2)
  w.wait(1)
  check(#w.calledWith('setAITopSpeed', 2) == before, 'and never held again')

  local cut = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 } })
  cut.call()
  cut.frame()
  cut.nextSession(0, race, { {}, {} })
  cut.sim.currentSessionIndex = 1
  cut.sessions = { race[1], race[1] }
  cut.frame()
  local s = cut.calledWith('setAITopSpeed', 1)
  check(s[#s] == FREE, 'a session ended under the safety car lets them go')
end)

-- The field round the lap once, at `speed(share)` km/h.
local function lapped(w, speed)
  for k = 0, 99 do
    w.frame(function()
      for i = 0, w.sim.carsCount - 1 do
        w.cars[i].splinePosition, w.cars[i].speedKmh = (k + 0.5) / 100, speed(k / 100)
      end
    end)
  end
end

-- DISC§6.4: a neutralised lap takes 35 % longer than a race lap as measured.
case('the safety car makes a lap 35 % longer than the race pace of the cars', function()
  local function pace(variant, speed, more, length)
    local w = game({ sanctions = (function()
      local s = { safety_car = variant }
      for k, v in pairs(more or {}) do s[k] = v end
      return s
    end)() }, { sessions = race, cars = { {}, {} }, trackLengthM = length })
    w.start()
    w.cars[1].racePosition, w.cars[0].racePosition = 1, 2
    lapped(w, speed)
    ui.button = function() return true end
    windowMain()
    ui.button = nil
    w.frame()
    return w.events('safety_car', 0)[1].pace_kmh, w
  end
  local flat = function() return 270 end
  same({ (pace({}, flat)) }, { 200 }, '270 km/h all round: 200')
  same({ (pace({ slower_percent = 50 }, flat)) }, { 180 }, 'the share is the ruleset\'s')
  -- Half the lap at 100, a corner taken no slower: the straights pay for it.
  same({ (pace({}, function(at) return at < 0.5 and 100 or 300 end)) }, { 125 }, 'a slow corner stays as it is')
  local stock = { american = true, stock_car = true }
  local function mph(...) return math.floor(pace(...) / 1.609344 + 0.5) end
  check(mph({ mph = 70 }, flat, stock) == 70, 'stock car: the speed published for the track')
  check(mph({}, flat, stock, 850) == 35 and mph({}, flat, stock, 2414) == 55 and mph({}, flat, stock, 4000) == 70,
    'none published: by the length of the oval')
  check(mph({}, function() return 150 end, stock, 4000) == 45, 'or a road course\'s')
end)

-- DISC§6.4: the virtual safety car, Grand Prix from 2015.
case('a short incident brings the virtual safety car, everyone slowed where they are', function()
  local w = underway({ virtual = true }, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  w.frame()
  check(#w.events('virtual_safety_car', 0) == 1 and #w.events('safety_car', 0) == 0, 'the virtual one, alone')
  check(w.said('^Virtual safety car: hold 90 km/h$'), 'the player told the speed')
  local held = w.calledWith('setAITopSpeed', 1)
  check(held[#held] == 90, '500 m behind the leader, it does not close up')
  w.frame(function() w.cars[2].speedKmh = 100 end)
  w.frame()
  check(w.said('^Virtual safety car ending$') and #w.events('green', 0) == 0, 'its end said before the green')
  later(w, 13)
  w.frame()
  check(#w.events('green', 0) == 1, 'then the green, wherever the leader is')
  local s = w.calledWith('setAITopSpeed', 1)
  check(s[#s] == FREE, 'the AI let go')
  check(#w.events('drive_through', 0) == 0, 'a player who kept to it has no penalty')
end)

case('an incident that lasts turns the virtual safety car into the real one', function()
  local w = underway({ virtual = true }, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  later(w, 31)
  w.frame()
  check(#w.events('safety_car', 0) == 1, 'past thirty seconds, the safety car')
end)

case('braking from full speed as the virtual safety car comes out is no fault, nor racing on past the flag', function()
  local function called()
    local w = underway({ virtual = true }, { { 2, 0.1, 1 }, { 2, 0.05, 2 }, { 2, 0.02, 3 } })
    w.frame(function() w.cars[2].speedKmh = 0 end)
    later(w, 11)
    w.frame(function() w.cars[2].speedKmh = 100 end)
    return w
  end
  local w = called()
  -- 200 m in the 4 s to react and brake, then 90 km/h.
  w.frame(function() w.cars[0].splinePosition = 0.1 + 200 / w.sim.trackLengthM end)
  later(w, 6)
  w.frame()
  w.frame(function() w.cars[0].splinePosition = w.cars[0].splinePosition + 150 / w.sim.trackLengthM end)
  later(w, 7)
  w.frame()
  check(#w.events('green', 0) == 1 and #w.events('drive_through', 0) == 0, 'the brakes given their time')
  local f = called()
  later(f, 6)
  f.frame()
  f.frame(function() f.cars[0].isRaceFinished, f.cars[0].splinePosition = true, 0.6 end)
  later(f, 7)
  f.frame()
  check(#f.events('green', 0) == 1 and #f.events('drive_through', 0) == 0, 'over the line: held to nothing')
end)

case('a car that stops behind the safety car keeps it out', function()
  local w = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  w.frame()
  w.frame(function() w.cars[2].speedKmh = 100 end)
  w.frame()
  check(#w.events('track_clear', 0) == 1, 'clear')
  w.frame(function() w.cars[1].speedKmh = 0 end)
  later(w, 11)
  w.frame()
  for lap = 3, 5 do w.frame(function() w.cars[0].lapCount = lap end) end
  check(#w.events('green', 0) == 0 and not w.said('^Safety car in this lap$'), 'another stopped: still out')
end)

case('the player who races on under the virtual safety car gets a drive-through', function()
  local w = underway({ virtual = true }, { { 2, 0.1, 1 }, { 2, 0.05, 2 }, { 2, 0.02, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  w.frame(function() w.cars[2].speedKmh = 100 end)
  later(w, 6)
  w.frame()
  w.frame(function() w.cars[0].splinePosition = 0.6 end)
  later(w, 7)
  w.frame()
  local dt = w.events('drive_through', 0)
  check(#dt == 1 and dt[1].rule == 'safety_car', '2.5 km in 7 s at 90 km/h')
end)

-- DISC§6.4: endurance and GT fix the speed, whatever the pace measured.
case('a full course yellow holds everyone at the speed the rules fix', function()
  local w = underway({ virtual = true, virtual_kmh = 80 }, { { 2, 0.1, 1 }, { 2, 0.05, 2 }, { 2, 0.02, 3 } }, nil,
    { pit_lane_speed = true, black_flag = true, black_flag_laps = 3, black_flag_laps_excluded = 'safety_car_or_virtual' })
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 120 end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  w.frame()
  check(#w.events('virtual_safety_car', 0) == 1 and w.said('^Full course yellow: hold 80 km/h$'), 'told by its name')
  check(w.said('^No drive%-through under the full course yellow$'), 'no penalty served under it')
  check(not w.said('[Vv]irtual'), 'never called the virtual safety car')
  local held = w.calledWith('setAITopSpeed', 1)
  check(held[#held] == 80, 'the AI at 80')
  w.frame(function() w.cars[2].speedKmh = 100 end)
  later(w, 6)
  w.frame()
  check(w.said('^Full course yellow ending$'), 'its end said')
  -- 80 km/h allows 221 m in 7 s with the margins; at 200 the player ran 390 m.
  w.frame(function() w.cars[0].splinePosition = w.cars[0].splinePosition + 390 / w.sim.trackLengthM end)
  later(w, 7)
  w.frame()
  local dt = w.events('drive_through', 0)
  check(#w.events('green', 0) == 1 and dt[#dt].rule == 'safety_car', 'raced on: a drive-through at the green')
end)

-- DISC§6.4: the world championship and the European series close the pit
-- entry under it, to its end; GT and the world championship to 2022 do not.
case('the pit entry closed under a full course yellow, where the rules close it', function()
  local function called(closed)
    local w = underway({ virtual = true, virtual_kmh = 80, virtual_pits_closed = closed },
      { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
    w.frame(function() w.cars[2].speedKmh = 0 end)
    later(w, 11)
    w.frame()
    return w
  end
  local function pit(w)
    w.frame(function() w.cars[0].isInPitlane = true end)
    w.frame(function() w.cars[0].isInPitlane = false end)
    return #w.events('drive_through', 0)
  end
  local w = called(true)
  check(w.said('^Full course yellow, pits closed: hold 80 km/h$'), 'said with it')
  check(pit(w) == 0, 'at the entry as it was called: in')
  later(w, 6)
  w.frame()
  check(pit(w) == 1 and w.said('^Pits closed under the full course yellow$'), 'then closed: a drive-through')
  w.frame(function() w.cars[2].speedKmh = 100 end)
  later(w, 13)
  w.frame()
  check(#w.events('green', 0) == 1 and pit(w) == 1, 'open at the green')
  local a = called(true)
  a.cars[0].isAIControlled = true
  later(a, 6)
  a.frame()
  check(pit(a) == 0, 'on autopilot, brought in by the game: no fault of the player')
  local o = called(nil)
  later(o, 6)
  o.frame()
  check(o.said('^Full course yellow: hold 80 km/h$') and pit(o) == 0, 'open where the rules leave them so')
end)

-- The rules' own number first, whatever the player reads (DISC§6.5).
case('a full course yellow says its 80 km/h, with the miles in brackets for who reads them', function()
  local w = underway({ virtual = true, virtual_kmh = 80 }, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.imperial = true
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  w.frame()
  check(w.said('^Full course yellow: hold 80 km/h %(50 mph%)$'), 'in race control')
end)

-- The fixed speed is the full course yellow's alone (DISC§6.4).
case('the safety car after a full course yellow runs at its own pace', function()
  local w = underway({ virtual = true, virtual_kmh = 80 }, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  later(w, 11)
  later(w, 31)
  w.frame()
  local out = w.events('safety_car', 0)
  check(#out == 1 and out[1].pace_kmh == 90, 'the safety car, not at 80')
end)

-- Seen in the game (Imola, 2026): an AI rocking in the gravel called the
-- safety car out, again and again.
case('an AI stuck off the track goes back to the pits and retires, no safety car', function()
  local w = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh, w.cars[2].wheelsOutside = 0, 4 end)
  later(w, 15)
  -- Rocking: over 10 km/h, no further than 10 m.
  w.frame(function() w.cars[2].speedKmh, w.cars[2].splinePosition = 14, 0.302 end)
  check(#w.events('retired', 2) == 0, 'not before 20 s')
  later(w, 6)
  w.frame()
  local out = w.events('retired', 2)
  check(#out == 1 and out[1].reason == 'stuck' and #w.calledWith('teleportCarTo', 2) == 1, 'back to its box, once')
  check(#w.events('safety_car', 0) == 0 and #w.events('stopped', 2) == 0, 'no safety car')
  check(#w.calledWith('setAINoInput', 2) == 1, 'kept there')

  local moving = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 } })
  for k = 1, 5 do
    moving.frame(function()
      moving.cars[1].speedKmh, moving.cars[1].wheelsOutside, moving.cars[1].splinePosition = 20, 4, 0.4 + k * 0.006
    end)
    later(moving, 8)
  end
  check(#moving.events('retired', 1) == 0, 'one finding its way back is left alone')

  local mine = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 } })
  mine.frame(function() mine.cars[0].speedKmh, mine.cars[0].wheelsOutside = 0, 4 end)
  later(mine, 30)
  mine.frame()
  check(#mine.calledWith('teleportCarTo', 0) == 0 and #mine.events('safety_car', 0) == 0, 'the player is left alone')
end)

-- DISC§6.4: a stage that ends under the safety car ends under it, as in the
-- real series: no second caution at the restart (found by `npm run referee:race`).
case('a stage ending under the safety car brings no caution of its own', function()
  local w = game({ sanctions = { safety_car = {}, stages = { 0.3 } } }, { sessions = race, cars = { {}, {} } })
  w.start()
  w.frame(function()
    for i = 0, 1 do
      local car = w.cars[i]
      car.lapCount, car.splinePosition, car.racePosition, car.speedKmh = 2, 0.5 - 0.1 * i, i + 1, 150
    end
  end)
  ui.button = function() return true end
  windowMain()
  ui.button = nil
  w.frame()
  check(#w.events('safety_car', 0) == 1, 'the safety car out on lap 2, at the call')
  w.frame(function() w.cars[0].lapCount = 3 end)
  check(#cautions(w) == 0, 'the stage ends on lap 3, under the safety car')
  w.frame(function() w.cars[0].lapCount = 4 end)
  check(#w.events('green', 0) == 1, 'the restart on lap 4')
  w.frame()
  check(#w.events('safety_car', 0) == 1, 'no caution for the stage after the restart')
end)

case('the lapped cars stay, take their lap back, or the first of them does', function()
  -- The leader, a lapped car just behind it, the second, another lapped car.
  local cars = { { 5, 0.5, 1 }, { 4, 0.45, 3 }, { 5, 0.3, 2 }, { 3, 0.2, 4 } }
  local function order(lapped)
    local w = underway({ lapped = lapped }, cars)
    w.call()
    local sc = w.events('safety_car', 0)[1]
    return sc and sc.order or {}
  end
  same(order(nil), { 0, 1, 2, 3 }, 'stay: the queue as it runs on the track')
  same(order('unlap'), { 0, 2, 1, 3 }, 'unlap: the lapped cars at the back, in race order')
  same(order('lucky_dog'), { 0, 2, 3, 1 }, 'lucky dog: the first lapped car only')
end)

-- The same lap-counter and spline mismatch as at the rolling start: a car
-- between the two was a lap out, and queued as lapped.
case('the safety car queue adds no lap between the line and the spline start', function()
  local w = underway({ lapped = 'unlap' }, { { 0, 0.9, 1 }, { 0, 0.8, 2 }, { 0, 0.5, 3 } })
  -- The line is where a lap is first counted: a little before the spline start.
  w.frame(function() w.cars[0].lapCount, w.cars[0].splinePosition = 1, 0.98 end)
  w.frame(function()
    w.cars[0].lapCount, w.cars[0].splinePosition = 2, 0.99
    w.cars[1].lapCount, w.cars[1].splinePosition = 1, 0.97
    w.cars[2].lapCount, w.cars[2].splinePosition = 1, 0.995
  end)
  w.call()
  local sc = w.events('safety_car', 0)[1]
  same(sc and sc.order or {}, { 0, 1, 2 }, 'the second, 100 m behind, is on the lead lap')
end)

-- Seen on the bench: called as a car crossed the line, it lapped the field at
-- full speed, and led by 38 s at the restart.
case('nobody runs ahead of the safety car queue at full speed', function()
  local function last(w, i)
    local s = w.calledWith('setAITopSpeed', i)
    return s[#s]
  end
  -- The line, counted a little after the spline start.
  local w = underway({ lapped = 'unlap' }, { { 1, 0.4, 4 }, { 1, 0.5, 1 }, { 1, 0.48, 2 }, { 1, 0.45, 3 } })
  w.frame(function() w.cars[1].lapCount, w.cars[1].splinePosition = 2, 0.004 end)
  -- The second over the start, its counter ticked, not yet at that point.
  w.frame(function()
    w.cars[1].splinePosition = 0.013
    w.cars[2].lapCount, w.cars[2].splinePosition = 2, 0.003
  end)
  w.call()
  w.frame()
  same(w.events('safety_car', 0)[1].order, { 1, 2, 3, 0 }, 'the second is second, not a lap ahead')
  w.frame(function() w.cars[2].splinePosition = 0.01 end)
  w.frame()
  same({ last(w, 1), last(w, 2) }, { 90, 90 }, 'the leader at the pace, the second 15 m behind it too')
  -- The leader in the pit lane at the call, out again ahead of the field.
  local p = underway({}, { { 2, 0.3, 4 }, { 2, 0.5, 1 }, { 2, 0.48, 2 }, { 2, 0.4, 3 } })
  p.frame(function() p.cars[1].isInPitlane = true end)
  p.call()
  p.frame(function() p.cars[1].isInPitlane, p.cars[1].splinePosition = false, 0.52 end)
  p.frame()
  check(last(p, 1) == 90, 'out of the pits first, it leads at the pace: ' .. tostring(last(p, 1)))
  check(last(p, 2) > 90, 'and the second closes up on it: ' .. tostring(last(p, 2)))
end)

case('the pits closed under the safety car until the leader crosses the line', function()
  local w = underway({ pits_closed = true }, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.call()
  check(w.said('pits closed'), 'the player told')
  w.frame(function() w.cars[1].isInPitlane = true end)
  w.frame(function() w.cars[1].isInPitlane = false end)
  check(#w.events('drive_through', 1) == 0, 'an AI, perhaps called in by the app, is not judged')
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  local dt = w.events('drive_through', 0)
  check(#dt == 1 and dt[1].rule == 'safety_car', 'the player in the closed pits: a drive-through')
  check(#w.events('drive_through_served', 0) == 0, 'not served by the passage that earned it')
  w.frame(function() w.cars[0].lapCount = 3 end)
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(#w.events('drive_through', 0) == 2, 'the leader over the line, the field still strung out: closed')
  -- The field in order behind it: open (DISC§6.4, a stand-in for the laps the pace takes to close it up).
  w.frame(function()
    w.cars[1].splinePosition, w.cars[2].splinePosition = 0.4995, 0.499
    w.cars[1].lapCount, w.cars[2].lapCount = 3, 3
  end)
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(#w.events('drive_through', 0) == 2, 'open again once the leader crossed the line and the field is bunched')
  check(w.said('Pits open'), 'the player told')
end)

case('the pits open anyway on the second lap behind the safety car', function()
  local w = underway({ pits_closed = true }, { { 2, 0.5, 1 }, { 2, 0.4, 2 }, { 2, 0.3, 3 } })
  w.frame(function() w.cars[2].speedKmh = 0 end)
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
  w.frame(function() w.sim.currentSessionTime, w.cars[0].lapCount = w.sim.currentSessionTime + 50000, 4 end)
  check(#w.events('green', 0) == 0, 'a car still on the track: the safety car stays out')
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(#w.events('drive_through', 0) == 0, 'a field that never bunches does not keep them closed for ever')
end)

case('the player who passes under the safety car gets a drive-through', function()
  local w = underway({}, { { 2, 0.49, 2 }, { 2, 0.5, 1 }, { 2, 0.3, 3 } })
  w.call()
  w.frame()
  w.frame(function() w.cars[0].splinePosition = 0.51 end)
  check(#w.events('drive_through', 0) == 1, 'past the leader')
  w.frame(function() w.cars[0].splinePosition = 0.52 end)
  check(#w.events('drive_through', 0) == 1, 'once for that pass')

  -- Past the second, the leader three quarters of a lap ahead: one pass.
  local far = underway({}, { { 2, 0.49, 3 }, { 2, 0.2, 1 }, { 2, 0.5, 2 } })
  far.call()
  far.frame()
  far.frame(function() far.cars[0].splinePosition = 0.51 end)
  far.frame(function() far.cars[0].splinePosition = 0.52 end)
  check(#far.events('drive_through', 0) == 1, 'the leader far ahead is not a second pass')

  local free = underway({}, { { 2, 0.49, 2 }, { 2, 0.5, 1 }, { 2, 0.3, 3 } })
  free.call()
  free.frame(function() free.cars[1].speedKmh = 0 end)
  free.frame(function() free.cars[0].splinePosition = 0.51 end)
  check(#free.events('drive_through', 0) == 0, 'past a stopped car: free')
end)

case('an AI past a stopped car follows the next car running, not round the lap', function()
  -- The leader, a stopped car, an AI behind it, the player at the back.
  local w = underway({}, { { 2, 0.1, 4 }, { 2, 0.42, 1 }, { 2, 0.40, 2 }, { 2, 0.39, 3 } })
  w.cars[2].speedKmh = 0
  w.call()
  same(w.events('safety_car', 0)[1].order, { 1, 2, 3, 0 }, 'the stopped car in its place')
  w.frame(function() w.cars[3].splinePosition = 0.41 end)
  local third = w.calledWith('setAITopSpeed', 3)
  same({ third[#third] }, { 107.5 }, '50 m behind the leader, not a lap behind the stopped car')
end)

case('a stopped leader does not lead the queue, and the restart comes', function()
  local w = underway({}, { { 2, 0.3, 3 }, { 2, 0.5, 1 }, { 2, 0.45, 2 } })
  w.cars[1].speedKmh = 0
  w.call()
  local sc = w.events('safety_car', 0)[1]
  same(sc.order, { 2, 0, 1 }, 'led by the first car running; the stopped one, ahead of it, at the back')
  w.frame(function() w.cars[2].lapCount = 4 end)
  check(#w.events('green', 0) == 1, 'the restart on the running leader')
end)

case('a lapped car at the back of the queue takes its lap back by driving round', function()
  -- The leader, the second, the first lapped car just behind it, the player two laps down.
  local cars = { { 3, 0.35, 4 }, { 5, 0.5, 1 }, { 5, 0.3, 2 }, { 4, 0.29, 3 } }
  local function speed(lapped)
    local w = underway({ lapped = lapped }, cars)
    w.call()
    w.frame()
    local s = w.calledWith('setAITopSpeed', 3)
    return s[#s]
  end
  same({ speed(nil) }, { 107.5 }, 'stays: 50 m behind the second')
  same({ speed('lucky_dog') }, { 130 }, 'lucky dog: a lap to make up')
end)

case('the player leading under the safety car keeps its pace', function()
  local function lead(seconds)
    local w = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 } })
    w.call()
    w.frame(function()
      w.sim.currentSessionTime = w.sim.currentSessionTime + seconds * 1000
      w.cars[0].lapCount = 5
    end)
    check(#w.events('green', 0) == 1, 'the restart')
    return #w.events('drive_through', 0)
  end
  check(lead(60) == 1, 'three laps in a minute: ran away')
  check(lead(600) == 0, 'three laps in ten minutes: at the pace')
end)

case('without physics access the safety car stays in', function()
  local w = underway({}, { { 2, 0.5, 1 }, { 2, 0.4, 2 } }, false)
  w.frame(function() w.cars[1].speedKmh = 0 end)
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
  check(#w.events('stopped', 1) == 1, 'the stop still noted')
  check(#w.events('safety_car', 0) == 0, 'nobody to hold: no safety car')
end)

-- The test mode (docs/essais-championnats/README.md): in a development build
-- only, a window of its own shows the last messages and facts, and the
-- autopilot; the main window stays as it was.
-- What a window draws, a text a line. The windows draw their titles and
-- figures character by character (spaced capitals, digits of one width):
-- the characters of one run, on one line at one size and close together,
-- are read back as one text.
local function window(draw, press)
  local texts, buttons = {}, {}
  local last = nil
  for _, item in ipairs(stand_in.draw(draw, press)) do
    if item[1] == 'dtext' then
      local s, size, x, y = item[2], item[3], item[4], item[5]
      if last and last.size == size and last.y == y and x > last.x and x - last.x <= size * 1.2 then
        texts[#texts] = texts[#texts] .. s
      else
        texts[#texts + 1] = s
      end
      last = { size = size, x = x, y = y }
    elseif item[1] == 'text' then
      texts[#texts + 1], last = item[2], nil
    elseif item[1] == 'button' then
      buttons[#buttons + 1] = item[2]
    end
  end
  return table.concat(texts, "\n"), table.concat(buttons, "\n")
end

case('the test mode shows what the player was told and the journal', function()
  local w = game({ test = true, sanctions = { track_limits = { warnings = 3, seconds = 5 } } },
    { sessions = race, cars = { {} } })
  w.start()
  w.frame(function() w.cars[0].wheelsOutside = 4 end)
  w.frame(function() w.cars[0].wheelsOutside = 0 end)
  local texts, buttons = window(windowTest)
  check(texts:find('Messages:', 1, true) ~= nil, 'the test window drawn')
  check(texts:find('Track limits: warning 1 of 3', 1, true) ~= nil, 'the message, kept')
  check(texts:find('off_track', 1, true) ~= nil, 'the fact of the journal')
  check(texts:find('Lap 0: ?, cuts 0', 1, true) ~= nil, 'the player\'s lap and whether it counts')
  check(buttons:find('Autopilot: off', 1, true) ~= nil, 'the autopilot offered')
  window(windowTest, 'Autopilot: off')
  local on = {}
  for _, c in ipairs(w.calls) do
    if c.name == 'setCarAutopilot' then on[#on + 1] = c.args[1] end
  end
  check(#on == 1 and on[1] == true, 'the car handed to the autopilot')
  local _, again = window(windowTest, 'Autopilot: on')
  check(again:find('Autopilot: on', 1, true) ~= nil, 'the button says it is on')
end)

case('the test window plays the calls whose release failed, as they are', function()
  local w = game({ test = true, sanctions = {} }, { sessions = race, cars = { {}, {} } })
  w.start()
  window(windowTest, 'No input')
  for _, b in ipairs({ 'setCarNoInput: off', 'setCarNoInput: on', 'lockUserControlsFor(10)',
    'lockUserControlsFor(0)', 'setAINoInput(1): off', 'setAINoInput(1): on' }) do
    window(windowTest, b)
  end
  local made = {}
  for _, c in ipairs(w.calls) do
    if c.name == 'setCarNoInput' or c.name == 'lockUserControlsFor' or c.name == 'setAINoInput' then
      made[#made + 1] = c.name .. '(' .. table.concat({ tostring(c.args[1]), tostring(c.args[2]) }, ',') .. ')'
    end
  end
  check(table.concat(made, ' ') == 'setCarNoInput(true,nil) setCarNoInput(false,nil) lockUserControlsFor(10,nil) '
    .. 'lockUserControlsFor(0,nil) setAINoInput(1,true) setAINoInput(1,false)', 'each call as it is: ' .. table.concat(made, ' '))
end)

-- The probes' game: two AIs of three tyre sets (one of them wet), an MGU-K of
-- four programs, a race of ten laps. `made(w)`: the calls to `physics` since
-- the last time it was asked, as Lua would write them.
local function probed(opts)
  local tyres = { { 'S', 'Soft' }, { 'W', 'Wet' }, { 'H', 'Hard' } }
  local w = game({ test = true, sanctions = {} }, { sessions = race, physics = opts and opts.physics,
    cars = { { fuelPerLap = 2 }, { fuel = 30, tyres = tyres, mguk = 4, fuelPerLap = 12 }, { fuel = 30, tyres = tyres } } })
  w.start()
  return w
end
local function made(w)
  local list = {}
  for _, c in ipairs(w.calls) do
    local args = {}
    for k = 1, #c.args do args[k] = tostring(c.args[k]) end
    list[#list + 1] = c.name .. '(' .. table.concat(args, ',') .. ')'
  end
  for k = #w.calls, 1, -1 do w.calls[k] = nil end
  return table.concat(list, ' ')
end
local function traced(w, text)
  local n = 0
  for _, line in ipairs(w.log) do
    if line:find('pitbox_probe', 1, true) == 1 and line:find(text, 1, true) then n = n + 1 end
  end
  return n
end

case('each probe makes its calls in order on the car aimed at, and traces them', function()
  local w = probed()
  local _, folded = window(windowTest)
  check(folded:find('Call', 1, true) == nil, 'every group folded at first: ' .. folded)
  made(w)
  window(windowTest, '>')
  for _, group in ipairs({ 'Pits', 'Fuel', 'Safety car', '2026', 'Name' }) do window(windowTest, group) end
  check(made(w) == '', 'aiming and unfolding call nothing')
  local _, buttons = window(windowTest)
  check(buttons:find('Delivery +1', 1, true) == nil, 'no delivery to change on car 2: ' .. buttons)
  window(windowTest, '<')
  local noted = #w.journal.events
  for _, p in ipairs({
    { 'Call', 'setAIPitStopRequest(1,true)' },
    { 'Cancel', 'setAIPitStopRequest(1,false)' },
    { 'Tyres now', 'setAITyres(1,2)' },
    { '+20 L, 1 lap', 'overrideAIRequestedFuel(1,50,1)' },
    { '+20 L, default', 'overrideAIRequestedFuel(1,50)' },
    { 'Off', 'overrideAIRequestedFuel(1,' .. tostring(math.huge) .. ')' },
    { 'Hold: no throttle', 'teleportCarTo(1,PIT) preventAIFromRetiring(1) setAITopSpeed(1,0) setAIThrottleLimit(1,0)' },
    { 'Release', 'setAITimeToStart(1,0) setAIStopCounter(1,0) setAITopSpeed(1,1000000000) setAIThrottleLimit(1,1) '
      .. 'setAIPitStopRequest(1,false) setAILapsToComplete(1,50) awakeCar(1)' },
    { 'Gear 1', 'engageGear(1,1)' },
    { '80 km/h', 'setAITopSpeed(1,80)' },
    { 'No limit', 'setAITopSpeed(1,1000000000)' },
    { 'Wing: off', 'setCarDRS(1,true)' },
    { 'Wing: on', 'setCarDRS(1,false)' },
    { 'Delivery +1', 'setMGUKDelivery(1,1)' },
    { 'Rename', 'setAIDriverName(1,Test Driver)' },
  }) do
    local before = #w.log
    window(windowTest, p[1])
    local got = made(w)
    check(got == p[2], p[1] .. ': ' .. got)
    check(#w.log == before + 1, p[1] .. ': one line of trace')
  end
  check(traced(w, 'car=1 [Tyres now] setAITyres(1, 2)') == 1, 'the call and its arguments, traced')
  w.cars[1].compoundIndex = 2
  window(windowTest, 'Tyres now')
  check(made(w) == 'setAITyres(1,0)', 'past the last set, the first dry one; never the wet one')
  w.cars[1].mgukDelivery = 3
  window(windowTest, 'Delivery +1')
  check(made(w) == 'setMGUKDelivery(1,0)', 'past the last program, the first')
  w.frame()
  check(#w.journal.events == noted, 'nothing of it in the journal')
end)

-- Seen in the game (Monza): the wait asked once held nobody.
case('an AI held is held again each frame, until released', function()
  local w = probed()
  window(windowTest, 'Safety car')
  window(windowTest, 'Hold: wait + brake')
  made(w)
  w.frame()
  local HELD = 'preventAIFromRetiring(1) setAITimeToStart(1,600) setAIStopCounter(1,2)'
  local got = made(w)
  check(got == HELD, 'asked again: ' .. got)
  local texts, buttons = window(windowTest)
  check(texts:find('Hold: wait + brake (on)', 1, true) and not buttons:find('Hold', 1, true), 'said, no second way on top')
  window(windowTest, 'Release')
  made(w)
  w.frame()
  check(made(w) == '', 'let go for good')
  window(windowTest, 'Hold: wait')
  w.nextSession(1, { race[1], race[1] }, { {}, {}, {} })
  made(w)
  w.frame()
  check(made(w) == '', 'nobody held in the next session')
end)

case('an AI put ahead of the player is moving, and only pushed at first', function()
  local w = probed()
  window(windowTest, 'Safety car')
  made(w)
  w.cars[0].splinePosition = 0.95
  window(windowTest, 'Put ahead')
  local got = made(w)
  check(got:find('setAICarPosition(1,', 1, true) and got:find('setAITopSpeed(1,80)', 1, true), 'placed, its pace held: ' .. got)
  w.frame()
  check(made(w):find('setCarVelocity(1,', 1, true) ~= nil, 'given its speed')
  w.wait(1)
  made(w)
  w.frame()
  check(made(w) == '', 'then on its own')
end)

case('a car of one dry set is offered no tyre probe', function()
  local w = game({ test = true, sanctions = {} },
    { sessions = race, cars = { {}, { tyres = { { 'S', 'Soft' }, { 'I', 'Intermediate' } } } } })
  w.start()
  local _, buttons = window(windowTest, 'Pits')
  check(buttons:find('Call', 1, true) ~= nil and buttons:find('Tyres', 1, true) == nil, 'no tyres: ' .. buttons)
end)

case('the race filled leaves alone a car whose lap is not measured', function()
  local w = probed()
  w.cars[0].lapCount = 4
  window(windowTest, 'Fuel')
  made(w)
  window(windowTest, 'Fill for the race')
  -- 2 L x (6 laps + 1); 12 L x 11 is over the tank of 100; car 2 has no fuelPerLap.
  local got = made(w)
  check(got == 'setCarFuel(0,14) setCarFuel(1,100)', 'the player and car 1: ' .. got)
  check(traced(w, 'car=2 [Fill for the race] not touched: fuelPerLap still 0') == 1, 'the trace says so for car 2')
end)

case('the armed probes play once, at the box and at the pit exit', function()
  local w = probed()
  window(windowTest, 'Pits')
  made(w)
  window(windowTest, 'Tyres in box')
  window(windowTest, 'Cancel on exit')
  local car = w.cars[1]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 60 end)
  w.frame(function() car.isInPit, car.speedKmh = true, 10 end)
  check(made(w) == '', 'nothing before it stands at its box')
  w.frame(function() car.speedKmh = 0 end)
  w.frame()
  local got = made(w)
  check(got == 'setAITyres(1,2)', 'the tyres, once: ' .. got)
  w.frame(function() car.isInPit = false end)
  check(made(w) == '', 'not cancelled in the lane')
  w.frame(function() car.isInPitlane = false end)
  w.frame()
  got = made(w)
  check(got == 'setAIPitStopRequest(1,false)', 'cancelled on the way out, once: ' .. got)
  w.stop(1, 20, 20)
  check(made(w) == '', 'nothing at the next stop')
end)

case('the trace follows the AIs aimed at, and only them', function()
  local w = probed()
  window(windowTest, 'Pits')
  window(windowTest, 'Call')
  local at = #w.log
  local car = w.cars[1]
  w.frame(function() car.isAIGoingToPits = true end)
  w.frame(function() car.isInPitlane, car.gear = true, 2 end)
  w.frame(function() car.isInPit, car.fuel = true, 29.8 end)
  w.frame(function() car.fuel = 29.4 end)
  w.frame(function()
    car.compoundIndex = 2
    car.wheels[0].tyreVirtualKM, car.wheels[3].tyreVirtualKM = 0, 0
  end)
  w.frame(function() car.speedKmh = 40 end)
  w.frame(function() w.cars[2].isInPitlane = true end)
  local got = {}
  for k = at + 1, #w.log do got[#got + 1] = w.log[k]:gsub('^pitbox_probe t=[%d.]+ lap=0 car=1 ', '') end
  check(table.concat(got, ' | ') == 'isAIGoingToPits: false -> true | isInPitlane: false -> true | '
    .. 'isInPit: false -> true | fuel: 30 -> 29.40 | compoundIndex: 0 -> 2 (Hard (H)) | '
    .. 'tyreVirtualKM back to zero: wheels 0 3 | moving', 'each change, a line: ' .. table.concat(got, ' | '))
  w.frame(function() car.gear = 1 end)
  check(traced(w, 'gear: 2 -> 1') == 1, 'its gear in the pits')
  local texts = window(windowTest)
  check(texts:find('gear: 2 -> 1', 1, true) ~= nil, 'the last lines shown in the window')
  check(texts:find('isAIGoingToPits', 1, true) == nil, 'the last three only')
end)

case('the cars dumped, even where the physics is refused', function()
  local w = probed({ physics = false })
  local _, buttons = window(windowTest)
  check(buttons == 'Dump cars', 'nothing else offered: ' .. buttons)
  window(windowTest, 'Dump cars')
  check(#w.log == 4, 'the game, then a line per car: ' .. #w.log)
  check(traced(w, 'csp=0.3.0 (3000) track=a_track physics.allowed=false') == 1, 'the game')
  check(traced(w, 'car=1 model=a_car tyres=[0:S/Soft (S), 1:W/Wet (W), 2:H/Hard (H)] fitted=0 km=10 wear=nil grip=nil fuel=30 maxFuel=100 '
    .. 'fuelPerLap=12 lapsLeft=10') == 1, 'its tyres and its fuel')
  check(traced(w, 'programs=[0:Program 0, 1:Program 1, 2:Program 2, 3:Program 3]') == 1, 'its programs, named')
end)

case('a new session disarms the probes, and nothing is traced out of the test mode', function()
  local w = probed()
  window(windowTest, 'Pits')
  window(windowTest, 'Tyres in box')
  w.nextSession(1, { race[1], race[1] }, { {}, { tyres = { { 'S', 'Soft' }, { 'H', 'Hard' } } } })
  made(w)
  w.stop(1, 20, 20)
  check(made(w) == '', 'nothing left armed')
  local released = game({ sanctions = {} }, { sessions = race, cars = { {}, {} } })
  released.start()
  released.stop(1, 20, 40)
  check(#released.log == 0, 'a released build writes no trace')
end)

case('a fact noted between two sessions keeps a time the journal can read', function()
  local w = game({ sanctions = { track_limits = { warnings = 3, seconds = 5 } } }, { sessions = race, cars = { {} } })
  w.start()
  w.frame(function() w.cars[0].wheelsOutside = 4 end)
  w.frame(function() w.cars[0].wheelsOutside, w.sim.currentSessionTime = 0, -1.7976931348623e308 end)
  local e = w.events('off_track', 0)
  check(#e == 1 and e[1].time_ms == 0, 'the time at zero: ' .. tostring(e[1] and e[1].time_ms))
end)

case('out of the test mode the window stays as it was', function()
  local w = game({ sanctions = { track_limits = { warnings = 3, seconds = 5 } } }, { sessions = race, cars = { {} } })
  w.start()
  local texts, buttons = window(windowTest)
  check(texts == 'Only in a development build of Pit Box.' and buttons == '', 'the test window says so, no autopilot')
  local main = window(windowMain)
  check(main:find('Messages:', 1, true) == nil, 'the main window shows no test panel')
end)

case('in the test mode the main window stays as it was', function()
  local w = game({ test = true, sanctions = { track_limits = { warnings = 3, seconds = 5 } } },
    { sessions = race, cars = { {} } })
  w.start()
  local main, buttons = window(windowMain)
  check(main:find('Messages:', 1, true) == nil and buttons == '', 'its test panel in its own window')
end)

-- The windows (DISC§6.5): drawn in Pit Box's look, opened with their phase.
-- `opened(w)`: the ids of the windows open, sorted.
local function opened(w)
  local ids = {}
  for id, s in pairs(w.windows) do
    if s.open then ids[#ids + 1] = id end
  end
  table.sort(ids)
  return table.concat(ids, ' ')
end

local STOP_1998 = {
  from_ms = 0, to_ms = 0, min_ms = 0, count = 1, from_percent = 15, to_percent = 70, min_tyres = 2,
  sanctions = { outside = { type = 'seconds', seconds = 5 } },
}
-- Opening in the first lap's run: 5 % of 10 laps.
local STOP_SOON = {
  from_ms = 0, to_ms = 0, min_ms = 0, count = 1, from_percent = 5, to_percent = 70, min_tyres = 0,
  sanctions = { outside = { type = 'seconds', seconds = 5 } },
}
local CONTEXT = {
  cars = { { name = 'Me', points = 18, position = 2 }, { name = 'Rival', points = 20, position = 1 } },
  pay = { { places = { 15, 12 }, lap_led = 1 } },
}

case('the default layout opens the windows of the session', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = { mandatory_stop = STOP_1998 } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.frame()
  check(opened(w) == 'standings stop', 'on the grid of a race with a stop: ' .. opened(w))
  w.start()
  check(opened(w) == 'stop strip', 'racing: the strip in place of the championship: ' .. opened(w))
  local q = game({ sessions = { { 'qualifying', 2 } }, context = CONTEXT, sanctions = {} },
    { sessions = { { type = SessionType.Qualify } }, cars = { {}, {} }, windows = true })
  q.frame()
  check(opened(q) == 'qualifying standings', 'a qualifying: ' .. opened(q))
  -- The one lap is a qualifying for the windows.
  local one = game({ sessions = { { 'one_lap_qualifying', 2 } }, context = CONTEXT, sanctions = {} },
    { sessions = { { type = SessionType.Qualify } }, cars = { {}, {} }, windows = true })
  one.frame()
  check(opened(one) == 'qualifying standings', 'a one-lap qualifying: ' .. opened(one))
end)

case('a window the player closed stays closed while its phase lasts', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = { mandatory_stop = STOP_1998 } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  w.windows.stop.open = false
  w.frame()
  check(not w.windows.stop.open, 'not opened again')
end)

-- DISC§6.5: never a window left empty on the screen (seen on the bench).
case('the pit board opens for its ten seconds only, never with the race strip', function()
  local function pass(w, lap)
    w.frame(function() w.cars[0].lapCount = lap end)
    w.frame()
  end
  local function start(stored)
    local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
      { sessions = race, cars = { {}, {} }, windows = true, stored = stored })
    w.start()
    return w
  end
  local w = start({ strip = 'never' })
  check(not w.windows.pitboard.open, 'nothing to show yet: closed')
  pass(w, 2)
  check(w.windows.pitboard.open, 'the line passed: open')
  w.wait(11)
  check(not w.windows.pitboard.open, 'ten seconds on: closed')
  pass(w, 3)
  check(w.windows.pitboard.open, 'the next pass: open again')
  w.windows.pitboard.open = false
  w.frame()
  w.wait(11)
  pass(w, 4)
  check(not w.windows.pitboard.open, 'closed by the player: not opened again')
  local s = start()
  pass(s, 2)
  check(s.windows.strip.open and not s.windows.pitboard.open, 'the strip says it already')
  s.windows.strip.open = false
  s.frame()
  s.frame()
  check(s.windows.pitboard.open, 'the strip closed by the player: the board in its place')
end)

-- DISC§6.5: race control on demand, by its key or the game's app bar.
case('race control stays closed in a race until the player asks for it', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
    { sessions = race, cars = { {}, {} }, windows = true, stored = { layout = 2 },
      places = { race = { open = true, x = 750, y = 18, w = 420, h = 120 } } })
  w.start()
  check(not w.windows.race.open, 'one left open by an earlier version closed too')
  package.loaded.windows.tell('Safety car: hold your place', 'warn')
  w.frame()
  check(not w.windows.race.open and w.windows.alert.open, 'a message: the alert alone')
  local function press(name)
    w.pressed[name] = true
    w.frame()
    w.pressed[name] = nil
    w.frame()
  end
  press('Pit Box/Race control')
  check(w.windows.race.open and window(windowRace):find('hold your place', 1, true) ~= nil, 'its key: the log, whole')
  press('Pit Box/Race control')
  check(not w.windows.race.open, 'its key again: closed')
end)

-- DISC§6.5: the championship when there is time to read it.
case('the championship shows on the grid, in the pits, neutralised, at the end and every five laps', function()
  local context = { cars = {}, pay = { { places = { 10, 6, 4 } } } }
  local cars = {}
  for k = 1, 6 do
    context.cars[k] = { name = 'Driver ' .. k, points = 60 - 10 * k, position = k }
    cars[k] = k == 1 and {} or { name = 'Driver ' .. k }
  end
  local function start(stored)
    local w = game({ sessions = { { 'race', 4 } }, context = context, sanctions = { safety_car = {} } },
      { sessions = race, cars = cars, windows = true, stored = stored })
    w.frame()
    for i = 0, 5 do w.cars[i].speedKmh = 150 end
    return w, function() return w.windows.standings.open end
  end
  local w, open = start()
  check(open(), 'on the grid')
  w.start()
  check(not open(), 'racing: gone')
  w.frame(function() w.cars[0].isInPitlane = true end)
  check(open(), 'in the pit lane')
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(not open(), 'out of it')
  ui.button = function() return true end
  windowMain()
  ui.button = nil
  w.frame()
  w.frame()
  check(open(), 'under the safety car')
  w.frame(function() for i = 0, 5 do w.cars[i].lapCount = 2 end end)
  w.frame()
  check(#w.events('green', 0) == 1 and not open(), 'the green')
  for lap = 3, 5 do
    w.frame(function() w.cars[0].lapCount = lap end)
    check(open() == (lap == 5), 'lap ' .. lap .. ': the reminder after five only')
  end
  w.wait(11)
  check(not open(), 'ten seconds of it')
  w.pressed['Pit Box/Championship'] = true
  w.frame()
  w.pressed['Pit Box/Championship'] = nil
  check(open(), 'at its key')
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(open(), 'the one the player opened stays after the pits')
  local never, shown = start({ standings_every = 0 })
  never.start()
  never.frame(function() never.cars[0].lapCount = 5 end)
  check(not shown(), 'no reminder at 0')
  never.frame(function() never.cars[0].isRaceFinished = true end)
  check(shown(), 'over the line')
end)

case('the championship shows the player between their two neighbours, with what separates them', function()
  local context = { cars = {}, pay = { { places = {} } } }
  local cars = {}
  for k = 1, 6 do
    context.cars[k] = { name = 'Driver ' .. k, points = k == 1 and 25 or 70 - 10 * k, position = k }
    cars[k] = k == 1 and {} or { name = 'Driver ' .. k }
  end
  local w = game({ sessions = { { 'race', 4 } }, context = context, sanctions = {} },
    { sessions = race, cars = cars, windows = true })
  w.start()
  -- 50, 40, 30, the player on 25, 20, 10.
  local texts = window(windowStandings):gsub('\n', ' ')
  check(texts:find('Driver 4', 1, true) and texts:find('You', 1, true) and texts:find('Driver 5', 1, true), 'the three: ' .. texts)
  check(not texts:find('Driver 3', 1, true) and not texts:find('Driver 6', 1, true), 'and no other: ' .. texts)
  check(texts:find('-5', 1, true) and texts:find('+5', 1, true), 'the points between them: ' .. texts)
end)

-- DISC§6.5: the race strip.
local function strip(season, stored, sanctions)
  local context = { cars = CONTEXT.cars, pay = CONTEXT.pay, discipline = 'grand_prix', season = season }
  local w = game({ sessions = { { 'race', 4 } }, context = context, sanctions = sanctions or {} },
    { sessions = race, cars = { {}, { name = 'Joe Okafor' }, { name = 'Ana Riva' } }, windows = true, stored = stored })
  w.start()
  w.frame(function()
    for i, place in ipairs({ 2, 1, 3 }) do
      local car = w.cars[i - 1]
      car.racePosition, car.speedKmh, car.splinePosition = place, 180, 0.5 - 0.01 * place
    end
  end)
  return w
end
local function stripTexts() return (window(windowStrip):gsub('\n', '')) end

case('the race strip says the place, the laps, the gaps and the laps timed', function()
  local w = strip(2026)
  check(w.windows.strip.open, 'open in the race')
  w.frame(function()
    for i = 0, 2 do w.cars[i].lapCount = 3 end
    w.cars[0].previousLapTimeMs, w.cars[0].bestLapTimeMs = 76481, 76102
  end)
  local texts = stripTexts()
  for _, s in ipairs({ 'P2/ 3', '4 / 10', '6 TO GO', 'AHEAD · OKAFOR', '+1.000', 'BEHIND · RIVA', '-1.000', '1:16.481', 'BEST 1:16.102' }) do
    check(texts:find(s, 1, true) ~= nil, s .. ': ' .. texts)
  end
  w.frame()
  local def = w.windows.strip
  check(math.abs(def.x + def.w / 2 - 960) < 1 and def.y + def.h <= 1080, 'centred at the foot: ' .. def.x .. ',' .. def.y)
  local right = 0
  for _, item in ipairs(stand_in.draw(windowStrip)) do
    if item[1] == 'dtext' then right = math.max(right, item[4] + stand_in.textWidth(item[2], item[3], item[7], item[8])) end
  end
  check(right <= def.w, 'every figure inside: ' .. right .. ' of ' .. def.w)
end)

-- A gap in time: a distance over the speed swells in every slow corner.
case('a gap is the time between two passages at the same point, and its trend a lap\'s change', function()
  local w = strip(2026)
  -- One lap in 100 s, a point each second; the car ahead `lead` seconds before.
  local function drive(lap, lead)
    for k = 0, 99 do
      local t = lap * 100 + k
      w.frame(function()
        w.sim.currentSessionTime = 10000 + t * 1000
        for i, d in ipairs({ 0, lead, -5 }) do
          local at = (t + d) / 100
          local car = w.cars[i - 1]
          car.splinePosition, car.lapCount = at % 1, math.max(0, math.floor(at + 1e-9))
          -- A hairpin at the last point: 30 km/h.
          car.speedKmh = k == 99 and 30 or 180
        end
      end)
    end
  end
  drive(1, 4)
  local texts = stripTexts()
  check(texts:find('+4.0', 1, true) ~= nil and texts:find('-5.0', 1, true) ~= nil, 'four seconds, in the hairpin too: ' .. texts)
  drive(2, 2)
  drive(3, 2)
  texts = stripTexts()
  check(texts:find('+2.0', 1, true) and texts:find('2.0 S/LAP', 1, true), 'closing by two seconds a lap: ' .. texts)
  drive(4, 2)
  check(not stripTexts():find('S/LAP', 1, true), 'steady: no trend: ' .. stripTexts())
end)

case('a car a lap ahead is a lap ahead, wherever it is on the track', function()
  local w = strip(2026)
  w.frame(function() w.cars[1].lapCount = 1 end)
  local texts = stripTexts()
  check(texts:find('+1 LAP', 1, true) and not texts:find('+1.000', 1, true), 'not a second: ' .. texts)
end)

case('the race strip says what to hold while the race is neutralised', function()
  local w = strip(2026, nil, { safety_car = {} })
  w.frame(function() for i = 0, 2 do w.cars[i].lapCount = 2 end end)
  ui.button = function() return true end
  windowMain()
  ui.button = nil
  w.frame()
  local texts = stripTexts()
  check(texts:find('SAFETY CAR', 1, true) and texts:find('HOLD15 M BEHIND OKAFOR', 1, true) or texts:find('HOLD  15 M BEHIND OKAFOR', 1, true),
    'the car to follow: ' .. texts)
  w.frame(function() w.cars[1].lapCount = 3 end)
  w.frame()
  check(stripTexts():find('IN THIS LAP', 1, true) ~= nil, 'the last lap: ' .. stripTexts())
  local v = strip(2026, nil, { safety_car = { virtual = true } })
  v.frame(function() v.cars[2].speedKmh = 0 end)
  v.frame(function() v.sim.currentSessionTime = v.sim.currentSessionTime + 11000 end)
  v.frame()
  texts = stripTexts()
  check(texts:find('VIRTUAL SAFETY CAR', 1, true) and texts:find('90 KM/H', 1, true), 'the virtual one: the speed: ' .. texts)
  check(window(windowPace):find('no overtaking', 1, true) ~= nil, 'and the pace window: ' .. window(windowPace))
  local y = strip(2026, nil, { safety_car = { virtual = true, virtual_kmh = 80 } })
  y.frame(function() y.cars[2].speedKmh = 0 end)
  y.frame(function() y.sim.currentSessionTime = y.sim.currentSessionTime + 11000 end)
  y.frame()
  texts = stripTexts()
  check(texts:find('FULL COURSE YELLOW', 1, true) and texts:find('80 KM/H', 1, true), 'at a fixed speed: ' .. texts)
  check(window(windowPace):find('FULL COURSE YELLOW', 1, true) ~= nil, 'its name: ' .. window(windowPace))
  y.imperial = true
  check(stripTexts():find('80 KM/H (50 MPH)', 1, true), 'read in miles, the strip: ' .. stripTexts())
  check(window(windowPace):find('Hold 80 km/h (50 mph), no overtaking', 1, true), 'and the pace window: ' .. window(windowPace))
end)

-- A penalty called, car 0 through the pit lane too fast and out.
local function speeding(w)
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 200 end)
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = false, 180 end)
end
-- The text within the last rectangle drawn, its own tile.
local function tileFits()
  local tile, first, last
  for _, item in ipairs(stand_in.draw(windowStrip)) do
    if item[1] == 'rect' then tile, first, last = item, nil, nil end
    if item[1] == 'dtext' then
      first = first or item[4]
      last = item[4] + stand_in.textWidth(item[2], item[3], item[7], item[8])
    end
  end
  return first and first >= tile[2] and last <= tile[4]
end
-- The tile of the strip holding `s`: whether it is there, its fill, and
-- whether it keeps to the window.
local function stripTile(w, s)
  -- Drawn, then the window sized to it.
  window(windowStrip)
  w.frame()
  local fill, right
  for _, item in ipairs(stand_in.draw(windowStrip)) do
    if item[1] == 'rect' then fill, right = item[6], item[4] end
  end
  local color = fill == 'rgba(225,37,27,1.00)' and 'red' or fill == 'rgba(255,184,28,1.00)' and 'amber' or 'none'
  local def = w.windows.strip
  return stripTexts():find(s, 1, true) ~= nil, color,
    right and right <= def.w + 1 and tileFits()
end

case('the race strip counts the laps left to serve a penalty, red on the last before the black flag', function()
  local w = strip(2026, nil, { pit_lane_speed = true, black_flag = true, safety_car = {} })
  local function at(lap, s, color)
    w.frame(function() for i = 0, 2 do w.cars[i].lapCount = lap end end)
    local there, fill, inside = stripTile(w, s)
    check(there and fill == color and inside, 'lap ' .. lap .. ': ' .. s .. ' in ' .. color .. ': ' .. fill .. ', ' .. stripTexts())
  end
  check(not stripTexts():find('DRIVE', 1, true), 'nothing owed, no tile')
  speeding(w)
  at(0, 'DRIVE-THROUGH · 3 LAPS', 'amber')
  at(1, 'DRIVE-THROUGH · 2 LAPS', 'amber')
  at(2, 'DRIVE-THROUGH · 1 LAP', 'red')
  w.frame(function() w.cars[0].isRequestingPitStop = true end)
  check(not stripTexts():find('BOX', 1, true), 'the penalty before the stop asked for')
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 60 end)
  w.frame(function() w.cars[0].isInPitlane = false end)
  check(not stripTexts():find('DRIVE', 1, true), 'served: gone')
end)

case('the race strip says the penalty in the series\' words, and under the safety car too', function()
  local us = strip(2026, nil, { pit_lane_speed = true, black_flag = true, american = true, stock_car = true })
  speeding(us)
  check(stripTile(us, 'PASS-THROUGH · 3 LAPS'), 'stock car: ' .. stripTexts())
  local sg = strip(1998, nil, { pit_lane_speed = true, pit_lane_penalty = 'stop_and_go', black_flag = true })
  speeding(sg)
  local said, _, fits = stripTile(sg, 'STOP-AND-GO 10 S · 3 LAPS')
  check(said and fits, 'the stop-go of the period: ' .. stripTexts())
  -- The longest it says: not past its tile.
  local out = strip(2026, nil, { pit_lane_speed = true, black_flag = true, black_flag_stops_scoring = true, american = true })
  speeding(out)
  out.frame(function() for i = 0, 2 do out.cars[i].lapCount = 3 end end)
  local unscored, red, within = stripTile(out, 'DRIVE-THROUGH · NOT SCORED')
  check(unscored and red == 'red' and within, 'not scored, within its tile: ' .. red .. ', ' .. stripTexts())
  local sc = strip(2026, nil, { pit_lane_speed = true, black_flag = true, safety_car = {} })
  speeding(sc)
  ui.button = function() return true end
  windowMain()
  ui.button = nil
  sc.frame()
  local there, fill, inside = stripTile(sc, 'DRIVE-THROUGH · 3 LAPS')
  check(stripTexts():find('SAFETY CAR', 1, true) and there and fill == 'amber' and inside, 'beside it: ' .. stripTexts())
end)

-- The race ends before the black flag: the penalty turns into time.
case('a penalty of the last laps never counts more laps than the race, nor goes red for a flag that cannot fall', function()
  local w = strip(2026, nil, { pit_lane_speed = true, black_flag = true })
  w.frame(function() for i = 0, 2 do w.cars[i].lapCount = 7 end end)
  stripTile(w, 'LAST LAP')
  local wide = w.windows.strip.w
  speeding(w)
  w.frame(function() for i = 0, 2 do w.cars[i].lapCount = 9 end end)
  local there, fill = stripTile(w, 'DRIVE-THROUGH · 1 LAP')
  check(there and fill == 'amber' and w.windows.strip.w == wide, 'the last lap, the strip no wider: ' .. fill .. ', ' .. stripTexts())
end)

case('BOX shows once the player asked for a stop: in the strip, on the pit board without one', function()
  local w = strip(2026)
  local there = stripTile(w, 'BOX')
  check(not there, 'not asked')
  w.frame(function() w.cars[0].isRequestingPitStop = true end)
  local shown, fill, inside = stripTile(w, 'BOX')
  check(shown and fill == 'amber' and inside, 'asked: ' .. stripTexts())
  w.frame(function() w.cars[0].isInPitlane = true end)
  check(not stripTile(w, 'BOX'), 'in the pit lane: said no more')
  w = strip(1975)
  w.frame(function() w.cars[0].isRequestingPitStop, w.cars[0].lapCount = true, 1 end)
  w.frame()
  check(not w.windows.strip.open and w.windows.pitboard.open and window(windowPitboard):find('BOX', 1, true) ~= nil,
    'the period without a strip: the board: ' .. window(windowPitboard))
end)

case('the race strip follows the period, or the player\'s choice, and steps aside for the TV', function()
  check(not strip(1992).windows.strip.open, 'before live gaps in the car: the pit board alone')
  check(strip(1994).windows.strip.open, 'from 1994')
  check(strip(1992, { strip = 'always' }).windows.strip.open, 'always')
  check(not strip(2026, { strip = 'never' }).windows.strip.open, 'never')
  local w = strip(2026, { immersion = 'tv', tv_hide = false })
  w.frame(function() w.sim.cameraMode = 3 end)
  check(not w.windows.strip.open, 'gone while the TV shows')
  w.frame(function() w.sim.cameraMode = 0 end)
  check(w.windows.strip.open, 'back in the car')
  w.windows.strip.open = false
  w.frame(function() w.sim.cameraMode = 3 end)
  w.frame(function() w.sim.cameraMode = 0 end)
  w.frame()
  check(not w.windows.strip.open, 'closed by the player, the TV does not bring it back')
  window(windowSettings, 'Never##strip')
  window(windowSettings, '##every=3')
  check(w.storage.strip == 'never' and w.storage.standings_every == 3, 'both set in the settings')
end)

case('race control says what is owed, and the game\'s banner never shows', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { track_limits = { warnings = 3, seconds = 5 } } },
    { sessions = race, cars = { {} }, windows = true })
  w.start()
  for _ = 1, 4 do
    w.frame(function() w.cars[0].wheelsOutside = 4 end)
    w.frame(function() w.cars[0].wheelsOutside = 0 end)
  end
  local texts = window(windowRace)
  check(texts:find('Track limits: +5 s', 1, true) ~= nil, 'the last word of the stewards')
  check(texts:find('LIMITS 3/3', 1, true) ~= nil, 'the warnings used up')
  check(texts:find('+5 S AT THE FINISH', 1, true) ~= nil, 'the time owed')
  check(#w.messages == 0, 'no banner of the game while the window is open')
  local long = 'Stay until every car has run (9 to go): the grid is made at the end'
  w.windows.race.open = true
  package.loaded.windows.tell(long)
  local fits, lines = true, 0
  for _, item in ipairs(stand_in.draw(windowRace)) do
    if item[1] == 'dtext' and item[7] == 'Barlow' and #item[2] > 1 then
      lines = lines + 1
      fits = fits and item[4] + stand_in.textWidth(item[2], item[3], item[7], item[8]) <= 420 - 10 + 0.01
    end
  end
  check(lines >= 2 and fits, 'every message keeps to the window: ' .. lines .. ' lines')
  check(window(windowRace):gsub('\n', ' '):find('the grid is made at the end', 1, true) ~= nil,
    'the last word whole, on two lines')
  package.loaded.windows.tell(long .. long)
  check(window(windowRace):find('...', 1, true) ~= nil, 'one too long for them is cut short')
  w.windows.race.open = false
  w.frame(function() w.cars[0].wheelsOutside = 4 end)
  w.frame(function() w.cars[0].wheelsOutside = 0 end)
  check(#w.messages == 0, 'a penalty takes the alert window, not the banner')
  package.loaded.windows.tell('You have the wheel')
  check(#w.messages == 0, 'the rest too, the window closed')
  w.wait(45)
  check(#w.messages == 0 and package.loaded.alerts.shown.text == 'You have the wheel', 'in the alert, in its turn')
end)

-- DISC§6.5: race control's foot lists all that is owed, from the state.
case('race control lists every sanction and obligation, on two lines if need be', function()
  local stop = { from_ms = 0, to_ms = 3600000, min_ms = 0, count = 2, sanctions = { outside = { type = 'seconds', seconds = 5 } } }
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { jump_start = 'graduated', pit_lane_speed = true,
    track_limits = { warnings = 0, seconds = 5 }, two_dry_compounds = true, mandatory_stop = stop } },
    { sessions = race, cars = { {} }, windows = true })
  local car = w.cars[0]
  car.splinePosition = 0.5
  w.frame()
  w.frame(function() car.splinePosition = 0.5 + 1 / 5000 end)
  w.frame(function() w.sim.isSessionStarted = true end)
  w.frame(function() car.wheelsOutside = 4 end)
  w.frame(function() car.wheelsOutside = 0 end)
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane = false end)
  -- Many messages after: the foot keeps them all.
  for k = 1, 6 do package.loaded.windows.tell('Filler ' .. k) end
  local texts = window(windowRace)
  for _, owed in ipairs({ 'DRIVE-THROUGH', 'JUMP START +5 S', '+5 S AT THE FINISH', 'STOP 0/2 DUE', '2ND COMPOUND DUE' }) do
    check(texts:find(owed, 1, true) ~= nil, owed .. ' listed: ' .. texts:gsub('\n', ' '))
  end
  local fits = true
  for _, item in ipairs(stand_in.draw(windowRace)) do
    if item[1] == 'rect' and item[4] > 420 + 0.01 then fits = false end
  end
  check(fits, 'every chip inside the window')
end)

-- DISC§6.5: seen in the game, no speed to hold on screen and no alert in the
-- player's eye.
case('the pace window says the speed to hold and the gap to the car followed', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { rolling_start = true, jump_start = 'seconds' } },
    { sessions = race, cars = { {}, { name = 'Pole' }, {} }, windows = true })
  w.cars[0].racePosition, w.cars[1].racePosition, w.cars[2].racePosition = 3, 1, 2
  w.cars[0].splinePosition, w.cars[1].splinePosition, w.cars[2].splinePosition = 0.492, 0.5, 0.496
  w.start()
  w.frame(function() w.cars[0].speedKmh = 118 end)
  w.frame()
  check(opened(w):find('pace') ~= nil, 'open during the formation lap: ' .. opened(w))
  local texts = window(windowPace)
  check(texts:find('118', 1, true) ~= nil and texts:find('TARGET 90 KM/H', 1, true) ~= nil, 'the speed and the target')
  check(texts:find('40 m', 1, true) ~= nil and texts:find('BEHIND POLE', 1, true) ~= nil, 'the gap: ' .. texts)
  check(texts:find('Close up: 15 m behind Pole', 1, true) ~= nil, 'what to do')
  w.frame(function() w.cars[0].splinePosition = 0.501 end)
  check(window(windowPace):find('Give the place back to Pole', 1, true) ~= nil, 'past the car followed')
  w.frame(function() w.cars[2].lapCount = 1 end)
  w.frame()
  check(opened(w):find('pace') == nil, 'closed at the green: ' .. opened(w))
end)

case('the pit lane shows its limit and alerts as soon as it is broken', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { pit_lane_speed = true } },
    { sessions = race, cars = { {} }, windows = true })
  w.start()
  w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 120 end)
  w.frame()
  check(opened(w):find('alert') ~= nil and opened(w):find('pace') ~= nil, 'both open: ' .. opened(w))
  local texts = window(windowPace)
  check(texts:find('LIMIT 80 KM/H', 1, true) ~= nil and texts:find('Too fast', 1, true) ~= nil, 'the limit: ' .. texts)
  check(window(windowAlert):lower():find('speeding in the pit lane', 1, true) ~= nil, 'said as it happens')
  check(#w.events('drive_through', 0) == 0, 'the drive-through itself on the way out')
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 6000 end)
  w.frame()
  check(opened(w):find('alert') == nil, 'the alert gone after a few seconds')
end)

case('the pace window follows the safety car, and stays shut without physics access', function()
  local w = underway({}, { { 2, 0.49, 2 }, { 2, 0.5, 1 } })
  w.call()
  w.frame()
  local texts = window(windowPace)
  check(texts:find('SAFETY CAR', 1, true) ~= nil and texts:find('BEHIND CAR 1', 1, true) ~= nil, 'the car followed: ' .. texts)
  check(texts:find('passing Car 1 is a drive%-through') == nil, '50 m back: not too close')
  local free = rolling({ {}, {} }, false)
  free.start()
  check(window(windowPace) == '', 'nobody held: no pace to show')
end)

case('under the safety car, a player with every car ahead in the pits is not told they lead', function()
  local w = underway({}, { { 2, 0.49, 2 }, { 2, 0.5, 1 } })
  w.call()
  w.frame()
  w.frame(function() w.cars[1].isInPitlane = true end)
  local texts = window(windowPace)
  check(texts:find('You lead', 1, true) == nil, 'P2 does not lead: ' .. texts:gsub('\n', ' '))
  check(texts:find('Nobody to follow on the track', 1, true) ~= nil, 'said as it is')
end)

case('a layout already laid places the windows added since, and only those', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = {} },
    { sessions = race, cars = { {} }, windows = true, stored = { layout = 2 } })
  w.start()
  local function at(id) return w.windows[id] and (w.windows[id].x .. ',' .. w.windows[id].y) end
  check(at('pace') == '1602,670' and at('alert') == '810,170', 'the new ones: ' .. tostring(at('pace')) .. ' ' .. tostring(at('alert')))
  check(at('race') == '0,0', 'the player\'s own place kept: ' .. tostring(at('race')))
end)

-- DISC§6.5: each window keeps to the edge it is nearest to, whole on the
-- screen at any scale.
case('a window grown by its scale keeps its edge and stays on the screen', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
    { sessions = race, cars = { {}, {} }, windows = true, stored = { layout = 2 },
      places = { standings = { open = true, x = 1650, y = 18, w = 250, h = 200 } } })
  w.start()
  local s = w.windows.standings
  local right = s.x + s.w
  window(windowSettings, 'Championship##standings=200')
  w.frame()
  w.frame()
  check(math.abs(s.x + s.w - right) < 1, 'twice the size, the right edge kept: ' .. s.x .. '+' .. s.w)
  check(s.x >= 0 and s.y >= 0 and s.x + s.w <= 1920 and s.y + s.h <= 1080, 'whole on the screen')
  window(windowSettings, '##all=200')
  w.frame()
  w.frame()
  check(s.x >= 0 and s.x + s.w <= 1920 and s.y + s.h <= 1080, 'four times the size, still whole: ' .. s.x .. '+' .. s.w)
end)

-- Seen in the game: a size asked once held one frame, the window flickering
-- while its slider moved, then cut once it was let go.
case('a window keeps the size of its scale once its slider is let go', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  window(windowSettings, 'Championship##standings=200')
  w.frame()
  local s = w.windows.standings
  local wide, high = s.w, s.h
  w.wait(1)
  check(wide == 500 and s.w == wide and s.h == high,
    'the size at 200 %, a second later: ' .. s.w .. 'x' .. s.h .. ', asked ' .. wide .. 'x' .. high)
end)

case('the alert shows under race control, centred', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = {} }, { sessions = race, cars = { {} }, windows = true })
  w.start()
  w.windows.race.open = true
  package.loaded.windows.tell('Track limits: +5 s', 'bad')
  window(windowAlert)
  w.frame()
  local r, a = w.windows.race, w.windows.alert
  check(a.open and a.y >= r.y + r.h, 'below race control: ' .. a.y .. ' under ' .. (r.y + r.h))
  check(math.abs(a.x + a.w / 2 - 960) < 1, 'centred: ' .. a.x .. '+' .. a.w)
end)

case('a fuel cut is an alert, what is left only race control\'s', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { fuel = { { per_km = 0.6 } } } },
    { sessions = race, cars = { { fuel = 45 } }, windows = true })
  w.start()
  w.frame()
  local alert = window(windowAlert):gsub('\n', ' ')
  check(alert:find('start fuel cut', 1, true) ~= nil and alert:find('L left', 1, true) == nil, 'the alert: ' .. alert)
end)

case('the green flag does not wipe the penalty given at it off the screen', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { rolling_start = true, jump_start = 'drive_through' } },
    { sessions = race, cars = { {}, {}, {} }, windows = true })
  for i = 0, 2 do w.cars[i].splinePosition = 0.5 - i * 0.004 end
  w.start()
  w.frame(function() w.cars[0].splinePosition = 0.6 end)
  w.frame(function() w.cars[1].lapCount = 1 end)
  -- Each alert in the order shown, over the next fifteen seconds.
  local shown = {}
  for _ = 1, 15000 / 16 do
    w.frame()
    local alert = window(windowAlert):gsub('\n', ' ')
    if alert ~= '' and alert ~= shown[#shown] then shown[#shown + 1] = alert end
  end
  local order = table.concat(shown, ' | ')
  local penalty, green = order:find('DRIVE-THROUGH box within 3 laps', 1, true), order:find('Green flag', 1, true)
  check(penalty ~= nil and green ~= nil and penalty < green, 'the penalty, then the green: ' .. order)
end)

-- DISC§6.5: what the player owes, and what they have done about it, is said
-- as it happens, the end of the session included.
-- The game's own penalty shows its banner, of no period, over ours.
case('the game is never asked for a penalty: Pit Box alone judges it served', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { pit_lane_speed = true, pit_lane_penalty = 'stop_and_go',
    jump_start = 'drive_through' } }, { sessions = race, cars = { {} }, windows = true })
  w.frame()
  w.frame(function() w.cars[0].splinePosition = 0.01 end)
  w.frame(function() w.sim.isSessionStarted = true end)
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane, car.speedKmh = false, 70 end)
  check(#w.events('drive_through', 0) == 1 and #w.events('stop_and_go', 0) == 1, 'both called')
  check(#w.events('drive_through_served', 0) == 1, 'the drive-through served through the lane')
  w.frame(function() car.isInPitlane = true end)
  w.frame(function() car.isInPit = true end)
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
  w.frame(function() car.isInPit = false end)
  w.frame(function() car.isInPitlane = false end)
  check(#w.events('stop_and_go_served', 0) == 1, 'the stop-and-go served at the box')
  for _, c in ipairs(w.calls) do check(c.name ~= 'setCarPenalty', 'no penalty of the game') end
  check(#w.messages == 0, 'no banner of the game')
end)

case('a drive-through served is said', function()
  local w = game({ sanctions = { pit_lane_speed = true } }, { sessions = race, cars = { {} } })
  w.start()
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane, car.speedKmh = false, 200 end)
  check(#w.events('drive_through', 0) == 1 and not w.said('served'), 'called on the way out, not served by it')
  w.frame(function() car.isInPitlane, car.speedKmh = true, 60 end)
  w.frame(function() car.isInPitlane = false end)
  check(w.said('Drive%-through served: pit lane speed'), 'the next passage serves it, and the player is told which')
end)

-- The bench's audit: a passage too fast that serves the drive-through owed
-- before it reads as if it served its own, unless it says which.
case('a passage that serves one drive-through and earns another says which it served', function()
  local w = game({ sanctions = { pit_lane_speed = true } }, { sessions = race, cars = { {} } })
  w.start()
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane, car.speedKmh = false, 200 end)
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane = false end)
  check(w.said('Drive%-through served: pit lane speed'), 'the first one served, by name')
  check(#w.events('drive_through', 0) == 2, 'the second one called at the same exit')
end)

case('a stop still missing when the window closes is said with its sanction', function()
  local stop = { from_ms = 0, to_ms = 2000, min_ms = 0, count = 1, sanctions = { outside = { type = 'seconds', seconds = 5 } } }
  local w = game({ sanctions = { mandatory_stop = stop } }, { sessions = race, cars = { {} } })
  w.start()
  w.wait(2.1)
  check(w.said('Mandatory stop missed: disqualified at the finish'), 'the player told')
end)

case('the window closes at the latest when the leader finishes', function()
  local stop = { from_ms = 0, to_ms = 3600000, min_ms = 0, count = 1, sanctions = { outside = { type = 'seconds', seconds = 5 } } }
  local w = game({ sanctions = { mandatory_stop = stop } }, { sessions = race, cars = { {}, {} } })
  w.start()
  w.frame(function() w.cars[1].isRaceFinished = true end)
  check(#w.events('stop_window_closed', 0) == 1, 'closed at the flag, an hour before its end')
  check(w.said('Mandatory stop missed'), 'the stop not made: missed')
end)

case('the race over is said with the place on the road and the time to add', function()
  local w = game({ sanctions = { track_limits = { warnings = 0, seconds = 5 }, pit_lane_speed = true } },
    { sessions = race, cars = { {}, {} } })
  w.start()
  local car = w.cars[0]
  w.frame(function() car.wheelsOutside = 4 end)
  w.frame(function() car.wheelsOutside = 0 end)
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane = false end)
  w.frame(function() car.isRaceFinished, car.racePosition = true, 2 end)
  check(w.said('Race over: P2 on the road, %+25 s %(%+20 s unserved%)'),
    'five for the limits, twenty for the drive-through not served, said as such')
  w.frame()
  local n = 0
  for _, m in ipairs(package.loaded.windows.said) do
    if m.text:find('Race over', 1, true) then n = n + 1 end
  end
  check(n == 1, 'said once')
end)

-- DISC§6, asked for Grand Prix 2026: the player was held to two dry compounds,
-- the AIs ran the race on one.
local DRY_AND_WET = { { 'S', 'Soft' }, { 'M', 'Medium' }, { 'W', 'Wet' } }
local function twoCompounds(sanctions, cars, opts)
  sanctions.two_dry_compounds = true
  opts = opts or {}
  opts.sessions, opts.cars = opts.sessions or race, cars
  local w = game({ sessions = { { 'race', 4 } }, sanctions = sanctions }, opts)
  w.start()
  -- Runs laps `from` to `to`, whole; returns the laps car `i` was called on.
  function w.lapsCalled(i, from, to)
    local laps = {}
    for lap = from, to do
      local before = #w.calledWith('setAIPitStopRequest', i)
      w.frame(function() w.cars[i].lapCount = lap end)
      w.frame()
      if #w.calledWith('setAIPitStopRequest', i) > before then laps[#laps + 1] = lap end
    end
    return laps
  end
  return w
end

case('an AI held to two dry compounds is called in and changes them at its box', function()
  local w = twoCompounds({ refuelling_banned = true }, { {}, { tyres = DRY_AND_WET, fuel = 50 } })
  local laps = w.lapsCalled(1, 1, 5)
  check(laps[1] == 5 and #laps == 1, '55 % of ten laps: on lap ' .. table.concat(laps, ','))
  local car = w.cars[1]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 60 end)
  w.frame(function() car.isInPit, car.speedKmh = true, 20 end)
  same(w.calledWith('setAITyres', 1), {}, 'not before it stands')
  w.frame(function() car.speedKmh = 0 end)
  w.frame()
  same(w.calledWith('setAITyres', 1), { 1 }, 'the next dry set, once')
  w.frame(function() car.compoundIndex, car.fuel = 1, 90 end)
  w.frame(function() car.isInPit = false end)
  w.frame(function() car.isInPitlane = false end)
  local stop = w.events('pit_stop', 1)[1]
  check(stop.compound_before == 0 and stop.compound_after == 1, 'both noted')
  local filled = w.calledWith('setCarFuel', 1)
  check(filled[#filled] == 50, 'the fuel the game added put back')
  same(w.lapsCalled(1, 6, 9), {}, 'done: not called again')
end)

case('an AI that did not come is called again, never too late to run a lap after', function()
  local w = twoCompounds({}, { {}, { tyres = DRY_AND_WET } })
  same(w.lapsCalled(1, 1, 9), { 5, 6, 7, 8 }, 'each lap, the last left out')
end)

case('the AIs do not all come in on the same lap', function()
  local cars = {}
  for k = 1, 20 do cars[k] = { tyres = DRY_AND_WET } end
  local w = twoCompounds({}, cars)
  local on = {}
  for lap = 1, 8 do
    w.frame(function() for i = 0, 19 do w.cars[i].lapCount = lap end end)
    for i = 1, 19 do
      if not on[i] and #w.calledWith('setAIPitStopRequest', i) > 0 then on[i] = lap end
    end
  end
  local most, per = 0, {}
  for i = 1, 19 do
    check(on[i] and on[i] >= 3 and on[i] <= 7, 'car ' .. i .. ' within the race: ' .. tostring(on[i]))
    per[on[i] or 0] = (per[on[i] or 0] or 0) + 1
    most = math.max(most, per[on[i] or 0])
  end
  check(most <= 6, 'six at most on one lap: ' .. most)
end)

case('no AI is called for a compound it does not owe or cannot fit', function()
  local wet = twoCompounds({}, { {}, { tyres = DRY_AND_WET } })
  wet.sim.rainWetness = 0.5
  same(wet.lapsCalled(1, 1, 9), {}, 'a wet race: the rule is off')
  local one = twoCompounds({}, { {}, { tyres = { { 'M', 'Medium' }, { 'W', 'Wet' } } } })
  same(one.lapsCalled(1, 1, 9), {}, 'a single dry set')
  local blind = twoCompounds({}, { {}, { tyres = DRY_AND_WET } }, { physics = false })
  same(blind.lapsCalled(1, 1, 9), {}, 'no physics access')
  local free = game({ sanctions = {} }, { sessions = race, cars = { {}, { tyres = DRY_AND_WET } } })
  free.start()
  free.frame(function() free.cars[1].lapCount = 6 end)
  same(free.calledWith('setAIPitStopRequest', 1), {}, 'no such rule')
end)

-- The user's race, 2026-12-31: called on lap 8, its ultrasofts were worn out
-- two laps before.
case('an AI on worn tyres comes in before its share of the race', function()
  local function one(km)
    local w = twoCompounds({}, { {}, { tyres = DRY_AND_WET, wearCurve = function(at) return 100 - at end } })
    for k = 0, 3 do w.cars[1].wheels[k].tyreVirtualKM = 1 end
    w.cars[1].wheels[2].tyreVirtualKM = km
    return w.lapsCalled(1, 1, 3)
  end
  same(one(4), {}, 'some grip lost: not yet')
  same(one(6), { 1, 2, 3 }, 'one worn tyre is enough')
end)

-- The user's race, 2026-12-31: on autopilot, the player's car ran on one
-- compound, was disqualified, and kept no pace.
case('the player\'s car on autopilot is driven as an AI: tyres, pit lane, pace', function()
  local function run(autopilot)
    local w = twoCompounds({ pit_lane_speed = true, safety_car = { virtual = true, slower_percent = 35 } },
      { { tyres = DRY_AND_WET, autopilot = autopilot }, { tyres = DRY_AND_WET } })
    local laps = w.lapsCalled(0, 1, 4)
    w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 90 end)
    w.frame(function() w.cars[0].isInPit, w.cars[0].speedKmh = true, 0 end)
    w.frame(function() w.cars[0].isInPit = false end)
    w.frame(function() w.cars[0].isInPitlane = false end)
    return w, laps
  end
  local w, laps = run(true)
  same(laps, { 3, 4 }, 'called in at its share of the race')
  same(w.calledWith('setAITyres', 0), { 1 }, 'its second compound')
  check(#w.events('speeding', 0) == 0, 'its speed is the game\'s')
  local mine, never = run(false)
  same(never, {}, 'a player at the wheel is never called')
  same(mine.calledWith('setAITyres', 0), {}, 'nor given tyres')
  check(#mine.events('speeding', 0) == 1, 'and answers for their speed')
end)

case('a car on autopilot is held to the safety car\'s pace, and let go even with the player back at the wheel', function()
  local function run(autopilot)
    local w = game({ sanctions = { safety_car = {} } }, { sessions = race, cars = { { autopilot = autopilot }, {}, {} } })
    w.start()
    ui.button = function() return true end
    windowMain()
    ui.button = nil
    w.frame()
    w.frame()
    return w, w.calledWith('setAITopSpeed', 0)
  end
  local w, held = run(true)
  check(#held > 0 and held[#held] < 1000, 'held')
  w.cars[0].isAIControlled = false
  for lap = 1, 6 do w.frame(function() for i = 0, 2 do w.cars[i].lapCount = lap end end) end
  held = w.calledWith('setAITopSpeed', 0)
  check(held[#held] >= 1000, 'let go at the green: ' .. tostring(held[#held]))
  local _, mine = run(false)
  same(mine, {}, 'a player at the wheel: never')
end)

case('an AI is not penalised for the speed the game brings it into the pit lane at', function()
  local w = game({ sanctions = { pit_lane_speed = true } }, { sessions = race, cars = { {}, {} } })
  w.start()
  w.frame(function() w.cars[1].isInPitlane, w.cars[1].speedKmh = true, 89 end)
  w.frame(function() w.cars[1].isInPitlane = false end)
  check(#w.events('speeding', 1) == 0 and #w.events('drive_through', 1) == 0, 'nothing called')
  check(#w.events('pit_lane', 1) == 1, 'the passage still noted')
end)

-- The user's race: 11.72 L, then 48.58 L in the frame the car got to its box.
case('fuel the game adds in the frame a car gets to its box is put back too', function()
  local w = game({ sanctions = { refuelling_banned = true } }, { sessions = race, cars = { {}, { fuel = 12 } } })
  w.start()
  w.frame(function() local c = w.cars[1]; c.isInPitlane, c.isInPit, c.fuel = true, true, 48 end)
  w.frame(function() w.cars[1].isInPit = false end)
  local set = w.calledWith('setCarFuel', 1)
  check(set[#set] == 12, 'as it came: ' .. tostring(set[#set]))
end)

case('a car the game does not give the tyres asked for is not called in for ever', function()
  local w = twoCompounds({}, { {}, { tyres = DRY_AND_WET } })
  w.tyresRefused = true
  same(w.lapsCalled(1, 5, 5), { 5 }, 'called')
  w.stop(1, 20, 20)
  same(w.lapsCalled(1, 6, 8), {}, 'and no more')
end)

case('an AI that owes no compound stops again only if new tyres win the stop back', function()
  local w = twoCompounds({}, { {}, { tyres = DRY_AND_WET, wearCurve = function(at) return 100 - at end } })
  local car = w.cars[1]
  local function wear(km) for k = 0, 3 do car.wheels[k].tyreVirtualKM = km end end
  car.bestLapTimeMs = 100000
  wear(0)
  w.stop(1, 20, 20)
  check(w.events('pit_stop', 1)[1].compound_after == 1, 'the second compound fitted')
  local fitted = #w.calledWith('setAITyres', 1)
  wear(10)
  same(w.lapsCalled(1, 5, 9), {}, '5 s a lap over four laps: not worth 30 s')
  wear(20)
  same(w.lapsCalled(1, 5, 5), { 5 }, '10 s a lap: worth it')
  -- The game's new tyres.
  wear(0)
  w.stop(1, 20, 20)
  check(#w.calledWith('setAITyres', 1) == fitted + 1, 'new tyres at that stop')
  w.stop(1, 20, 20)
  check(#w.calledWith('setAITyres', 1) == fitted + 1, 'none at a stop made for something else')
end)

case('race control shows the second compound an AI still owes, and no miss at the line', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { two_dry_compounds = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  w.frame(function() w.sim.focusedCar = 1 end)
  check(window(windowRace):find('2ND COMPOUND DUE', 1, true) ~= nil, 'due, the camera on it')
  w.frame(function() w.cars[1].isRaceFinished = true end)
  check(window(windowRace):find('2ND COMPOUND', 1, true) == nil, 'no sanction for an AI: none said')
end)

case('a race on time calls the AIs by the time run', function()
  local w = twoCompounds({}, { {}, { tyres = DRY_AND_WET } }, { sessions = { { type = SessionType.Race, laps = 0 } } })
  local function at(minutes)
    w.frame(function()
      w.sim.currentSessionTime = minutes * 60000
      w.sim.sessionTimeLeft = (60 - minutes) * 60000
      w.cars[1].lapCount, w.cars[1].previousLapTimeMs = minutes, 90000
    end)
    return #w.calledWith('setAIPitStopRequest', 1)
  end
  check(at(20) == 0, 'a third of the hour: not yet')
  check(at(35) == 1, 'past its share: called')
  check(at(58) == 1, 'less than two laps left: too late')
end)

case('a race finished on one dry compound is said disqualified', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { two_dry_compounds = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  w.frame(function() w.cars[0].isRaceFinished = true end)
  check(w.said('DQ: one dry compound'), 'the sanction said at the line')
  check(window(windowRace):find('2ND COMPOUND MISSED', 1, true) ~= nil, 'and shown')
end)

-- The bench's audit: over the line, the foot still said DRIVE-THROUGH.
case('over the line, race control shows an unserved drive-through as the time it costs', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { pit_lane_speed = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 120 end)
  w.frame(function() car.isInPitlane = false end)
  check(window(windowRace):find('DRIVE-THROUGH', 1, true) ~= nil, 'owed in the race')
  w.frame(function() car.isRaceFinished = true end)
  local foot = window(windowRace)
  check(foot:find('DRIVE-THROUGH NOT SERVED +20 S', 1, true) ~= nil, 'converted at the finish: ' .. foot:gsub('\n', ' '))
end)

-- Seen in the game (Albert Park): AI that never left the grid brought the
-- safety car out ten seconds after every start.
case('a car slow to leave its grid slot is no incident before forty seconds', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { safety_car = {} } }, { sessions = race, cars = { {}, {}, {} } })
  for i = 0, 2 do w.cars[i].speedKmh = 0 end
  w.start()
  w.frame(function() w.cars[0].speedKmh, w.cars[1].speedKmh = 200, 200 end)
  w.wait(38)
  check(#w.events('safety_car', 0) == 0, 'the AI still on its slot: the race goes on')
  w.wait(4)
  check(#w.events('safety_car', 0) == 1, 'left there for good, it is one')
end)

-- Seen in the game: « Restart » kept the safety car of the race before.
case('a race restarted from the game starts afresh, its facts with it', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { safety_car = {} } }, { sessions = race, cars = { {}, {} } })
  w.start()
  for i = 0, 1 do w.cars[i].speedKmh = 200 end
  w.wait(2)
  package.loaded.pacing.request()
  w.wait(2)
  check(package.loaded.pacing.neutralised() == 'safety_car', 'the safety car out')
  w.frame(function() w.sim.currentSessionTime, w.sim.isSessionStarted = -7000, false end)
  w.frame()
  check(package.loaded.pacing.neutralised() == nil, 'gone with the race left')
  check(#w.events('safety_car', 0) == 0 and #w.events('race_start', 0) == 0, 'and so are its facts')
  local free = w.calledWith('setAITopSpeed', 1)
  check(free[#free] == 1e9, 'the AI let go')
  w.start()
  check(#w.events('race_start', 0) == 1, 'the new start noted')
end)

case('the qualifying over is said with the place, once the last lap is done', function()
  local w = game({ sessions = { { 'qualifying', 2 } }, sanctions = {} },
    { sessions = { { type = SessionType.Qualify } }, cars = { {}, {} } })
  local car = w.cars[0]
  w.frame(function() w.sim.isSessionStarted, w.sim.sessionTimeLeft = true, 1000 end)
  w.frame(function() w.sim.sessionTimeLeft, car.lapCount = 0, 3 end)
  check(not w.said('Qualifying over'), 'the lap the player is on still counts')
  w.frame(function() car.lapCount, car.bestLapTimeMs, car.racePosition = 4, 90500, 3 end)
  check(w.said('Qualifying over: P3, 1:30.500'), 'the place and the time')
end)

case('a qualifying lap lost is said at the off, once, and not on the lap out', function()
  local w = game({ sessions = { { 'qualifying', 2 } }, sanctions = {} },
    { sessions = { { type = SessionType.Qualify } }, cars = { {} } })
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.isInPit = true, true end)
  w.frame(function() car.isInPitlane, car.isInPit = false, false end)
  w.frame(function() car.lapCutsCount = 1 end)
  check(not w.said('Lap invalid'), 'the lap out of the pits: nothing to lose')
  w.frame(function() car.lapCount = 1 end)
  w.frame(function() car.lapCutsCount = 2 end)
  check(w.said('Lap invalid: no time this lap'), 'said at the cut')
  w.frame(function() car.lapCutsCount = 3 end)
  local n = 0
  for _, m in ipairs(package.loaded.windows.said) do
    if m.text:find('Lap invalid', 1, true) then n = n + 1 end
  end
  check(n == 1, 'once a lap')
end)

-- DISC§6.1, DISC§6.2: a crew's relays, as Pit Box judges them on the way back.
local CREW = { { { name = '', human = true }, { name = 'Teammate' } }, { { name = '' }, { name = 'B' } } }
local function relayRace(extra)
  local sanctions = { crews = CREW }
  for k, v in pairs(extra) do sanctions[k] = v end
  return game({ sessions = { { 'race', 4 } }, sanctions = sanctions }, { sessions = race, cars = { {}, {} }, windows = true })
end
-- A stop of the player, Ctrl+H pressed at the box or not.
local function relayStop(w, press)
  local car = w.cars[0]
  w.frame(function() car.isInPitlane = true end)
  w.frame(function() car.isInPit = true end)
  w.frame(function() w.pressed['Pit Box/Hand over'] = press or nil end)
  w.frame(function() w.pressed = {} end)
  w.frame(function() car.isInPit = false end)
  w.frame(function() car.isInPitlane = false end)
end

case('a stop without the driver change the rule wants is not counted', function()
  local stop = { from_ms = 0, to_ms = 3600000, min_ms = 0, count = 2, driver_change = true,
    sanctions = { outside = { type = 'seconds', seconds = 5 } } }
  local w = relayRace({ mandatory_stop = stop })
  w.start()
  relayStop(w, false)
  check(w.said('no driver change, not counted'), 'the player told')
  check(window(windowStop):find('0/2 made', 1, true) ~= nil, 'not counted: ' .. window(windowStop))
  relayStop(w, true)
  check(window(windowStop):find('1/2 made', 1, true) ~= nil, 'handed over: counted')
end)

case('a rolling start\'s stint starts at the green, not on the formation lap', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { crews = CREW, rolling_start = true, driving = { max_stint_ms = 600000 } } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.cars[0].splinePosition, w.cars[1].splinePosition = 0.496, 0.5
  w.start()
  w.wait(120)
  check(window(windowRace):find('STINT', 1, true) == nil, 'no stint running on the formation lap')
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 1, 1 end)
  w.frame()
  local foot = window(windowRace)
  check(foot:find('STINT 10:00 LEFT', 1, true) or foot:find('STINT 9:59 LEFT', 1, true),
    'the whole stint at the green: ' .. foot:gsub('\n', ' '))
end)

case('a stint too short to drive a lap and come in by calls nobody in', function()
  local w = relayRace({ driving = { max_stint_ms = 60000 } })
  w.start()
  w.frame(function() w.cars[1].previousLapTimeMs = 90000 end)
  w.wait(30)
  check(#w.calledWith('setAIPitStopRequest', 1) == 0, 'a minute\'s stint at 1:30 a lap: no call every lap')
end)

case('a stint over the maximum is said as it goes over, and costs at its end', function()
  local w = relayRace({ driving = { max_stint_ms = 60000 } })
  w.start()
  w.frame()
  local foot = window(windowRace)
  check(foot:find('STINT 0:59 LEFT · NEXT: TEAMMATE', 1, true) or foot:find('STINT 1:00 LEFT · NEXT: TEAMMATE', 1, true),
    'the time left and who is next: ' .. foot:gsub('\n', ' '))
  w.wait(61)
  check(w.said('Driving time: over the maximum, box now'), 'said as it goes over')
  check(window(windowRace):find('STINT OVER BY', 1, true) ~= nil, 'race control shows it')
  relayStop(w, true)
  check(w.said('Driving time: over the maximum, %+20 s at the finish'), 'a second over: a drive-through\'s time')
  local boxNow = 0
  for _, m in ipairs(package.loaded.windows.said) do
    if m.text:find('box now', 1, true) then boxNow = boxNow + 1 end
  end
  check(boxNow == 1, 'not said again at the stop for the driver getting out: ' .. boxNow)
end)

case('the next teammate is called in before their stint ends', function()
  local w = relayRace({ driving = { max_stint_ms = 300000 } })
  w.start()
  w.frame(function() w.cars[0].previousLapTimeMs = 60000 end)
  w.wait(250)
  relayStop(w, true)
  local before = #w.calledWith('setAIPitStopRequest', 0)
  w.wait(250)
  check(#w.calledWith('setAIPitStopRequest', 0) == before + 1, 'the teammate on autopilot called in')
end)

-- DISC§6.5: no alert replaced before it is shown; the most urgent first.
case('the alerts queue, a penalty before an obligation before information', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = {} }, { sessions = race, cars = { {} }, windows = true })
  w.start()
  local windows = package.loaded.windows
  windows.tell('Information', 'good')
  windows.tell('Obligation', 'warn')
  windows.tell('Penalty', 'bad')
  local shown = {}
  for _ = 1, 20000 / 16 do
    w.frame()
    local alert = window(windowAlert)
    if alert ~= '' and alert ~= shown[#shown] then shown[#shown + 1] = alert end
  end
  local order = table.concat(shown, ' | ')
  check(order == 'CLEARED\nInformation | PENALTY\nPenalty | WARNING\nObligation', 'each shown, the most urgent first: ' .. order)
end)

case('the banner waits for the one shown to end', function()
  local w = game({ sanctions = {} }, { sessions = race, cars = { {} } })
  w.start()
  package.loaded.windows.tell('First')
  package.loaded.windows.tell('Second')
  check(#w.messages == 1, 'one banner at a time')
  w.wait(6.1)
  check(w.messages[2] == 'Second', 'the next after six seconds')
end)

case('the championship window projects the table if the race ended now', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
    { sessions = race, cars = { {}, { name = 'Rival' } }, windows = true })
  w.start()
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 1, 1 end)
  local texts = window(windowStandings)
  local you, rival = texts:find('You', 1, true), texts:find('Rival', 1, true)
  check(you and rival and you < rival, 'leading the race and a lap: ahead of the leader of the table')
  check(texts:find('34', 1, true) ~= nil, '18 + 15 + the lap led')
  check(texts:find('32', 1, true) ~= nil, '20 + 12')
  check(texts:find('+1', 1, true) ~= nil, 'the player up one place on the table')
end)

-- The bench's audit: disqualified at the finish, the player still scored P2.
case('a car to be disqualified scores nothing and takes nobody\'s place', function()
  local stop = { from_ms = 0, to_ms = 60000, min_ms = 0, count = 1, sanctions = { outside = { type = 'seconds', seconds = 5 } } }
  local ctx = { cars = { { name = 'Me', points = 10, position = 2 }, { name = 'Rival', points = 20, position = 1 } },
    pay = { { places = { 15, 12 } } } }
  local w = game({ sessions = { { 'race', 4 } }, context = ctx, sanctions = { mandatory_stop = stop } },
    { sessions = race, cars = { {}, { name = 'Rival' } }, windows = true })
  w.start()
  w.wait(61)
  check(w.said('Mandatory stop missed'), 'neither stopped: both to be disqualified')
  local texts = window(windowStandings)
  check(not texts:find('+15', 1, true) and not texts:find('+12', 1, true), 'nobody paid: ' .. texts:gsub('\n', ' '))
  -- The leader alone disqualified: the player, second on the road, paid P1.
  w = game({ sessions = { { 'race', 4 } }, context = ctx, sanctions = { mandatory_stop = stop } },
    { sessions = race, cars = { {}, { name = 'Rival' } }, windows = true })
  w.start()
  w.frame(function() w.cars[0].racePosition, w.cars[1].racePosition = 2, 1 end)
  w.tyreStop(0, 0, 0)
  w.wait(61)
  texts = window(windowStandings)
  check(texts:find('+15', 1, true) ~= nil and not texts:find('+12', 1, true), 'second on the road, first classified: ' .. texts:gsub('\n', ' '))
end)

-- The moves of the table, a signed figure before the name: none while the
-- table is all ties at nothing (seen in the game, a first round all moving).
local function moves(items)
  local n = 0
  for _, it in ipairs(items) do
    if it[1] == 'dtext' and it[2]:match('^[+-]%d+$') and it[4] < 40 then n = n + 1 end
  end
  return n
end

case('the championship window shows no move before any points', function()
  local blank = { cars = { { name = 'Me', points = 0, position = 1 }, { name = 'Rival', points = 0, position = 2 } },
    pay = { { places = { 15, 12 } } } }
  local w = game({ sessions = { { 'race', 4 } }, context = blank, sanctions = {} },
    { sessions = race, cars = { {}, { name = 'Rival' } }, windows = true })
  w.start()
  w.frame(function() w.cars[0].racePosition, w.cars[1].racePosition = 2, 1 end)
  check(moves(stand_in.draw(windowStandings)) == 0, 'a tie at nothing: nobody moved')
end)

case('the championship window shows the player\'s move once there are points', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
    { sessions = race, cars = { {}, { name = 'Rival' } }, windows = true })
  w.start()
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 1, 1 end)
  check(moves(stand_in.draw(windowStandings)) > 0, 'up one place: the move drawn')
end)

case('the championship window names the drivers as the game does', function()
  local w = game({ sessions = { { 'race', 4 } }, context = CONTEXT, sanctions = {} },
    { sessions = race, cars = { {}, { name = 'Nicola Larini' } }, windows = true })
  w.start()
  local texts = window(windowStandings)
  check(texts:find('Nicola Larini', 1, true) and not texts:find('Rival', 1, true), 'the livery\'s driver, not the car')
end)

case('the pit board shows as the player passes the pits, ten seconds', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { mandatory_stop = STOP_1998 } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  check(window(windowPitboard) == '', 'nothing before the line')
  w.frame(function() w.cars[0].lapCount = 3 end)
  local board = window(windowPitboard)
  check(board:find('P1', 1, true) and board:find('LAPS LEFT\n7', 1, true), 'the place and the laps to go: ' .. board)
  check(board:find('BOX', 1, true) ~= nil, 'in the stop window: come in')
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
  check(window(windowPitboard) == '', 'gone after ten seconds')
end)

case('the pit board does not count the formation lap in the race\'s laps', function()
  -- Ten laps in the game, one of them the formation lap: a race of nine.
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { rolling_start = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 1, 1 end)
  w.frame(function() w.cars[0].lapCount = 2 end)
  local board = window(windowPitboard)
  check(board:find('LAP 2 / 9', 1, true) ~= nil, 'the second racing lap of nine: ' .. board)
  check(board:find('LAPS LEFT\n8', 1, true) ~= nil, 'eight laps to go, this one counted: ' .. board)
end)

case('the stop window says when the stop is due and when it is made', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { mandatory_stop = STOP_1998 } },
    { sessions = race, cars = { {} }, windows = true })
  w.start()
  local texts = window(windowStop)
  check(texts:find('NOT YET', 1, true) and texts:find('15-70 % of the race · 2 tyres', 1, true), 'before: ' .. texts)
  w.frame(function() w.cars[0].lapCount = 3 end)
  check(window(windowStop):find('BOX\nwithin 4 laps', 1, true) ~= nil, 'lap 3 of 10, the window to 70 %: box, 4 laps left')
  w.frame(function() w.cars[0].lapCount = 6 end)
  check(window(windowStop):find('BOX THIS LAP', 1, true) and window(windowStop):find('LAST LAP', 1, true),
    'lap 6: the last lap to start it')
  w.tyreStop(0, 4, 2)
  check(window(windowStop):find('DONE', 1, true) ~= nil, 'two tyres changed in it: done')
  w.frame(function() w.cars[0].lapCount, w.cars[0].isRaceFinished = 10, true end)
  check(not w.windows.stop.open, 'over the line: closed')
  local soon = game({ sessions = { { 'race', 4 } }, sanctions = { mandatory_stop = STOP_SOON } },
    { sessions = race, cars = { {} }, windows = true })
  soon.start()
  check(window(windowStop):find('Opens this lap', 1, true) ~= nil, 'opening in the lap run: ' .. window(windowStop))
end)

case('the stop window says missed when the race ends without the stop', function()
  local stop = { from_ms = 0, to_ms = 3600000, min_ms = 0, count = 1, sanctions = { outside = { type = 'seconds', seconds = 5 } } }
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { mandatory_stop = stop } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  w.frame(function() w.cars[0].previousLapTimeMs = 90000 end)
  check(window(windowStop):find('within 10 laps', 1, true) ~= nil, 'an hour of window at 1:30 a lap, ten laps to race')
  w.frame(function() w.cars[0].lapCount = 7 end)
  check(window(windowStop):find('within 3 laps', 1, true) ~= nil, 'lap 7 of 10: three, not the window\'s forty')
  w.frame(function() w.cars[1].isRaceFinished = true end)
  check(window(windowStop):find('MISSED', 1, true) ~= nil, 'the leader over the line: missed, not open')
end)

-- DISC§6.5: the window says what counts, so that nobody believes a second
-- lap is lost.
-- DISC§6.5, asked after a race watched from other cars: the windows said the
-- player's figures whatever car the camera followed.
case('the windows speak of the car the camera follows', function()
  local cars = { {}, { name = 'Rival' }, { name = 'Third' } }
  local context = { cars = { { name = 'A', points = 5, position = 3 }, { name = 'Rival', points = 9, position = 1 },
    { name = 'Third', points = 7, position = 2 } }, pay = { { places = {} } }, year = 2026 }
  local w = game({ sessions = { { 'race', 4 } }, context = context,
    sanctions = { mandatory_stop = STOP_1998, pit_lane_speed = true, track_limits = { warnings = 3, seconds = 5 } } },
    { sessions = race, cars = cars, windows = true })
  w.start()
  w.frame(function()
    w.cars[0].racePosition, w.cars[1].racePosition, w.cars[2].racePosition = 3, 1, 2
    w.cars[0].lapCount, w.cars[1].lapCount, w.cars[2].lapCount = 2, 3, 2
  end)
  w.frame(function() w.cars[1].wheelsOutside = 4 end)
  w.frame(function() w.cars[1].wheelsOutside = 0 end)
  local function follow(i) w.frame(function() w.sim.focusedCar = i end) end
  local function has(fn, s, why) local t = window(fn):gsub('\n', ' ') check(t:find(s, 1, true) ~= nil, why .. ': ' .. t) end
  has(windowStrip, 'POSITION P3', 'the player first')
  has(windowRace, 'LIMITS 0/3', 'their count')
  follow(1)
  has(windowStrip, 'RIVAL P1', 'the strip, named')
  has(windowStop, 'RIVAL · lap 4', 'its place in the race')
  has(windowRace, 'RIVAL · LIMITS 1/3', 'its count')
  has(windowRace, 'RIVAL · PENDING', 'what it owes')
  check(window(windowPitboard) == '', 'no board before its own pass')
  w.frame(function() w.cars[1].lapCount = 4 end)
  has(windowPitboard, 'RIVAL', 'its board')
  w.frame(function() w.cars[1].isInPitlane, w.cars[1].speedKmh = true, 61 end)
  has(windowPace, 'PIT LANE', 'what holds it')
  has(windowPace, 'Rival: Pit lane: 80 km/h', 'and who')
  follow(-1)
  has(windowStrip, 'POSITION P3', 'nobody followed: the player')
  check(window(windowPace) == '', 'who is not in the pit lane')
  follow(9)
  has(windowStrip, 'POSITION P3', 'a car the race does not have: the player')
end)

case('behind the safety car, the pace window says what the car followed by the camera holds', function()
  local w = underway({}, { { 2, 0.49, 2 }, { 2, 0.5, 1 } })
  w.call()
  w.frame(function() w.sim.focusedCar = 1 end)
  local texts = window(windowPace):gsub('\n', ' ')
  check(texts:find('SAFETY CAR', 1, true) and texts:find('Car 1: leads, holds', 1, true), 'the leader: ' .. texts)
end)

case('the qualifying window says the time, the place and the lap of the car followed', function()
  local w = game({ sessions = { { 'qualifying', 2 } }, sanctions = {} },
    { sessions = { { type = SessionType.Qualify } }, cars = { {}, { name = 'Rival' } }, windows = true })
  w.frame(function()
    w.cars[0].bestLapTimeMs, w.cars[1].bestLapTimeMs = 90000, 89800
    w.cars[0].racePosition, w.cars[1].racePosition = 2, 1
    w.sim.focusedCar = 1
  end)
  w.frame(function() w.cars[1].lapCutsCount = 1 end)
  local texts = window(windowQualifying):gsub('\n', ' ')
  check(texts:find('RIVAL', 1, true) and texts:find('BEST LAP', 1, true) and texts:find('1:29.800', 1, true)
    and texts:find('P1', 1, true), 'its time: ' .. texts)
  check(texts:find('INVALID', 1, true) ~= nil, 'its lap lost: ' .. texts)
  check(not w.said('Lap invalid'), 'nothing said to the player')
end)

case('the qualifying window says what counts and the gap to pole', function()
  local w = game({ sessions = { { 'qualifying', 2 } }, context = { cars = {}, pay = { { places = { 1 } } } },
    sanctions = {} }, { sessions = { { type = SessionType.Qualify } }, cars = { {}, {} }, windows = true })
  w.frame(function()
    w.cars[0].bestLapTimeMs, w.cars[0].racePosition = 90000, 2
    w.cars[1].bestLapTimeMs, w.cars[1].racePosition = 89800, 1
  end)
  local texts = window(windowQualifying)
  check(texts:find('QUALIFYING', 1, true) and texts:find('BEST LAP COUNTS', 1, true), 'the rule first')
  check(texts:find('POLE +1 PT', 1, true) ~= nil, 'what the pole pays')
  check(texts:find('1:30.000', 1, true) and texts:find('+0.200', 1, true), 'the time and the gap: ' .. texts)
end)

-- DISC§9.2: a grid from the best of two qualifyings shows, in the second,
-- the first one's best while it stands.
case('the second qualifying of a best-of grid shows the first one\'s best', function()
  local two = { { type = SessionType.Qualify }, { type = SessionType.Qualify } }
  local function run(best_of)
    local w = game({ sessions = { { 'qualifying', 1 }, { 'qualifying', 2 } }, sanctions = { best_of_qualifying = best_of } },
      { sessions = two, cars = { {}, {} }, windows = true })
    w.frame(function()
      w.cars[0].bestLapTimeMs, w.cars[1].bestLapTimeMs = 88000, 89000
    end)
    -- The game's next session: its bests start again.
    w.frame(function()
      w.sim.currentSessionIndex = 1
      w.cars[0].bestLapTimeMs, w.cars[0].racePosition = 0, 2
      w.cars[1].bestLapTimeMs, w.cars[1].racePosition = 88500, 1
    end)
    return window(windowQualifying)
  end
  local texts = run(true)
  check(texts:find('YOUR BEST · Q1', 1, true) and texts:find('1:28.000', 1, true), 'the first one\'s time: ' .. texts)
  check(texts:find('P1', 1, true) ~= nil, 'still on pole on the combined times')
  texts = run(nil)
  check(texts:find('Q1', 1, true) == nil and texts:find('1:28.000', 1, true) == nil, 'the last qualifying alone: ' .. texts)
end)

-- DISC§13.2: the one lap the player runs alone.
local ONE_LAP = { { type = SessionType.Qualify } }
local function oneLap(cars)
  local w = game({ sessions = { { 'one_lap_qualifying', 2 } }, sanctions = {} },
    { sessions = ONE_LAP, cars = cars or { {}, {}, {} } })
  for i = 0, #w.cars do w.cars[i].isInPitlane = true end
  w.frame()
  return w
end
-- DISC§9.5: a Grand Prix season says who goes out when, and on which fuel.
case('a one-lap qualifying says the running order and the race fuel where the season has them', function()
  local function said(one_lap)
    local w = game({ sessions = { { 'one_lap_qualifying', 3 } }, sanctions = {}, context = { one_lap = one_lap } },
      { sessions = ONE_LAP, cars = { {}, {} } })
    w.frame()
    return w
  end
  local w = said({ { order = 'reversed_first', place = { 7, 20 }, race_fuel = true } })
  check(w.said('^Running order: you go out 7 of 20$') and w.said('^This lap is run on race fuel$'), 'both')
  local first = said({ { order = 'standings', race_fuel = false } })
  check(not first.said('Running order') and not first.said('race fuel'), 'the season\'s first round: neither')
end)
-- The calls of `name` whose first argument is `first`, by their second.
local function calls(w, name, first)
  local found = {}
  for _, c in ipairs(w.calls) do
    if c.name == name and c.args[1] == first then found[#found + 1] = tostring(c.args[2]) end
  end
  return table.concat(found, ' ')
end
-- How the AI are held, as `calls` says it.
local HELD = tostring(1e6)
-- Car `i` laps: out to the line, round, over it again; the game counting
-- each lap at the line.
local function lap(w, i, ms, valid)
  local car = w.cars[i]
  w.frame(function() car.isInPitlane, car.splinePosition, car.speedKmh = false, 0.97, 150 end)
  w.frame(function() car.splinePosition, car.lapCount = 0.01, car.lapCount + 1 end)
  w.frame(function() car.splinePosition = 0.6 end)
  w.frame(function() car.splinePosition = 0.99 end)
  w.frame(function()
    car.splinePosition, car.lapCount, car.previousLapTimeMs, car.isLastLapValid = 0.02, car.lapCount + 1, ms, valid ~= false
  end)
  w.wait(1.1)
end
local function anyCall(w, names)
  for _, c in ipairs(w.calls) do
    if names[c.name] then return true end
  end
  return false
end

case('a one-lap qualifying keeps every AI in its pit and leaves the player free', function()
  local w = oneLap()
  check(calls(w, 'setAITimeToStart', 1) == HELD and calls(w, 'setAITimeToStart', 2) == HELD, 'the AI wait in their pits')
  check(w.said('One%-lap qualifying: you run alone'), 'the player told')
  w.wait(60)
  check(calls(w, 'setAITimeToStart', 1) == HELD, 'and never go')
  check(not anyCall(w, { setCarNoInput = true, lockUserControlsFor = true, teleportCarTo = true,
    disableCarCollisions = true, setAINoInput = true }), 'the player neither locked nor moved')
end)

case('the lap after the lap out is the one, noted with its time', function()
  local w = oneLap()
  lap(w, 0, 90500)
  local done = w.events('one_lap', 0)
  check(#done == 1 and done[1].ms == 90500 and done[1].valid == true, 'the time and that it counts, in the journal')
  check(w.said('Your lap: 1:30.500'), 'the time said')
  check(w.said('you can leave'), 'the player told they may leave')
  lap(w, 0, 89000)
  check(#w.events('one_lap', 0) == 1, 'a second lap is not noted: it does not count')
end)

case('a flying lap ended coming into the pits counts', function()
  local w = oneLap({ {}, {} })
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.lapCount = false, 1 end)
  check(#w.events('one_lap', 0) == 0, 'the lap out of the pits is no flying lap')
  w.frame(function() car.isInPitlane, car.lapCount, car.previousLapTimeMs, car.isLastLapValid = true, 2, 90000, true end)
  w.wait(1.1)
  check(#w.events('one_lap', 0) == 1 and w.events('one_lap', 0)[1].ms == 90000, 'the line crossed in the pit lane ends it')
end)

case('a one-lap session restarted holds the AI again', function()
  local w = oneLap()
  w.wait(30)
  w.frame(function() w.sim.currentSessionTime = 0 end)
  check(calls(w, 'setAITimeToStart', 1) == HELD .. ' ' .. HELD, 'held again after the restart')
  lap(w, 0, 91000)
  check(w.events('one_lap', 0)[1].ms == 91000, 'the laps counted afresh')
end)

case('the clock between two sessions is no restart', function()
  local w = oneLap()
  w.wait(5)
  w.frame(function() w.sim.currentSessionTime = -1.7976931348623e308 end)
  check(calls(w, 'setAITimeToStart', 1) == HELD, 'not held again')
end)

case('an invalid lap gives no time, in the journal and the window', function()
  local w = oneLap({ {}, {} })
  w.cars[0].bestLapTimeMs = 62915
  lap(w, 0, 62915, false)
  check(w.events('one_lap', 0)[1].valid == false, 'noted as not counting')
  check(w.said('Qualifying over: no time, P2'), 'said, with the back of the grid')
  local texts = window(windowQualifying)
  check(not texts:find('1:02.915', 1, true) and texts:find('Lap invalid: no time', 1, true), 'no time: ' .. texts)
end)

-- The bench's audit: the window kept 'Flying lap' 76 s after the cut.
case('a cut on the flying lap shows it lost at once, and nothing after it', function()
  local w = oneLap({ {}, {} })
  local car = w.cars[0]
  w.frame(function() car.isInPitlane = false end)
  w.frame(function() car.lapCount = 1 end)
  check(window(windowQualifying):find('Flying lap', 1, true) ~= nil, 'the flying lap under way')
  w.frame(function() car.lapCutsCount = 1 end)
  check(w.said('Lap invalid: no time this lap'), 'said at the cut')
  check(window(windowQualifying):find('Lap invalid: no time', 1, true) ~= nil, 'and shown at once')
  lap(w, 0, 91000, false)
  w.frame(function() car.lapCount = car.lapCount + 1 end)
  w.frame(function() car.lapCutsCount = 2 end)
  local n = 0
  for _, m in ipairs(package.loaded.windows.said) do
    if m.text:find('Lap invalid', 1, true) then n = n + 1 end
  end
  check(n == 1, 'a lap after the one lap loses nothing: ' .. n)
end)

case('the qualifying window says what the player is to do', function()
  local w = oneLap({ {}, {} })
  local texts = window(windowQualifying)
  check(texts:find('ONE FLYING LAP', 1, true) and texts:find('One lap out, then one flying lap', 1, true), texts)
  lap(w, 0, 91000)
  texts = window(windowQualifying)
  check(texts:find('1:31.000', 1, true) and texts:find('the others\' times come after', 1, true), texts)
end)

case('an ordinary qualifying holds nobody', function()
  local w = game({ sessions = { { 'qualifying', 1 } }, sanctions = {} }, { sessions = ONE_LAP, cars = { {}, {} } })
  w.wait(20)
  check(calls(w, 'setAITimeToStart', 1) == '' and #w.events('one_lap', 0) == 0, 'everyone drives as they will')
end)

-- DISC§6: the tyre rules Pit Box judges after the race, said in it. A stop
-- of the player that puts on compound `to`.
local function compoundStop(w, to)
  local car = w.cars[0]
  w.frame(function() car.isInPitlane = true end)
  w.frame(function() car.isInPit = true end)
  w.frame(function() car.compoundIndex = to end)
  w.frame(function() car.isInPit = false end)
  w.frame(function() car.isInPitlane = false end)
end

case('tyres changed where it is banned: warned at the pit entry, the time said at the exit', function()
  local w = game({ sanctions = { tyre_change_banned = true } }, { sessions = race, cars = { {} } })
  w.start()
  compoundStop(w, 0)
  check(w.said('No tyre changes: a change costs %+20 s'), 'warned on entering the pit lane')
  check(not w.said('Tyres changed'), 'the same compound: nothing owed')
  compoundStop(w, 1)
  check(w.said('Tyres changed: %+20 s at the finish'), 'a new compound: the time said')
  compoundStop(w, 0)
  local said = 0
  for _, m in ipairs(package.loaded.windows.said) do
    if m.text:find('Tyres changed', 1, true) then said = said + 1 end
  end
  check(said == 1, 'judged once a race, as Pit Box does')
end)

case('a banned tyre change is warned of in the middle of the screen', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { tyre_change_banned = true } },
    { sessions = race, cars = { {} }, windows = true })
  w.start()
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame()
  local alert = window(windowAlert):gsub('\n', ' ')
  check(alert:lower():find('no tyre changes', 1, true) ~= nil, 'the alert: ' .. alert)
end)

case('two dry compounds: reminded at each stop until the second is on', function()
  local w = game({ sanctions = { two_dry_compounds = true } }, { sessions = race, cars = { {} } })
  w.start()
  compoundStop(w, 0)
  check(w.said('Two dry compounds: fit the other one'), 'reminded on entering the pit lane')
  compoundStop(w, 2)
  check(w.said('Two dry compounds: done'), 'the second on: said done')
  local n = #w.messages
  compoundStop(w, 0)
  check(#w.messages == n, 'nothing more said once done')
end)

case('a wet race owes no second compound', function()
  local w = game({ sanctions = { two_dry_compounds = true } }, { sessions = race, cars = { {} } })
  w.sim.rainWetness = 0.5
  w.start()
  w.frame()
  compoundStop(w, 0)
  check(not w.said('Two dry compounds'), 'the rule is off in the wet')
end)

case('race control shows the second compound due and the tyre time owed', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { two_dry_compounds = true, tyre_change_banned = true } },
    { sessions = race, cars = { {} }, windows = true })
  w.start()
  check(window(windowRace):find('2ND COMPOUND DUE', 1, true) ~= nil, 'due before the stop')
  compoundStop(w, 1)
  local texts = window(windowRace)
  check(texts:find('2ND COMPOUND DUE', 1, true) == nil, 'gone once fitted')
  check(texts:find('+20 S AT THE FINISH', 1, true) ~= nil, 'the tyre change owed')
end)

-- The period sanctions (DISC§6.6).
assert(loadfile((arg[0]:match('^(.*[/\\])') or '') .. 'referee-bench-period.lua'))({
  case = case, check = check, game = game, race = race, stand_in = stand_in, window = window, opened = opened,
  underway = underway,
})

-- Stock car and American open-wheel (DISC§16).
assert(loadfile((arg[0]:match('^(.*[/\\])') or '') .. 'referee-bench-us.lua'))({
  case = case, check = check, game = game, race = race, window = window, underway = underway, cautions = cautions,
})

-- What the windows show of the season and of the period's TV.
assert(loadfile((arg[0]:match('^(.*[/\\])') or '') .. 'referee-bench-tv.lua'))({
  CONTEXT = CONTEXT, STOP_1998 = STOP_1998, case = case, check = check,
  game = game, race = race, stand_in = stand_in, window = window,
})

-- Every message the bench saw keeps to one line of Race control at 100 %:
-- a longer one was cut short in the game (« Two dry compounds: fit the other
-- compound at this st... »), the lines after the last holding one each.
current = 'every message fits Race control'
local last = package.loaded.windows
for _, m in ipairs(last and last.said or {}) do stand_in.everSaid[m.text] = m.level end
local counted = 0
for text, level in pairs(stand_in.everSaid) do
  counted = counted + 1
  check(last.raceFits(text, level), ('too long for Race control at 100 %%: %s'):format(text))
end
check(counted > 50, 'the bench said enough to be a check: ' .. counted)

-- LuaJIT loads no file with more than 200 local variables at its top level:
-- past it the app does not start at all. Said here while there is still room
-- for the change under way; the way out is a module of its own (`pacing.lua`).
current = 'every script keeps room for more top-level locals'
local ROOM = 20
local folder = SCRIPT:match('^(.*[/\\])')
for _, name in ipairs({ 'pitbox_referee', 'windows', 'alerts', 'layout', 'onelap', 'pacing', 'probes', 'tyres', 'stops', 'fuel', 'relays', 'theme', 'paint', 'tv',
  'tvmodern', 'timing', 'strip', 'lexicon' }) do
  local file = assert(io.open(folder .. name .. '.lua', 'rb'))
  local source = file:read('*a')
  file:close()
  check(loadstring(('local _ '):rep(ROOM) .. source) ~= nil,
    ('%s.lua: fewer than %d top-level locals left before it no longer loads'):format(name, ROOM))
end

print(('referee bench: %d passed, %d failed'):format(passed, failures))
os.exit(failures == 0 and 0 or 1)
