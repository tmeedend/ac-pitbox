-- Stock car and American open-wheel on the referee bench (DISC§16): their
-- words and units, the pit road under caution and before a stage's end, and
-- the stage a late caution ends. Loaded by referee-bench.lua, which passes
-- its helpers.

local B = ...
local case, check, game, race, window, underway = B.case, B.check, B.game, B.race, B.window, B.underway

-- Car 0 through the pit lane at `kmh`, and out.
local function through(w, kmh)
  local car = w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, kmh end)
  w.frame(function() car.isInPitlane, car.speedKmh = false, 200 end)
end

-- The car on the pit road, then off it.
local function pit(w)
  w.frame(function() w.cars[0].isInPitlane = true end)
  w.frame(function() w.cars[0].isInPitlane = false end)
end

local STOCK = { pits_closed = true, lapped_wait = true, lapped = 'lucky_dog' }

case('the series says pass-through and pit road, the others drive-through and pit lane', function()
  local sanctions = { pit_lane_speed = true, american = true, stock_car = true }
  local w = game({ sessions = { { 'race', 4 } }, sanctions = sanctions },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  through(w, 120)
  check(w.said('Pass%-through: box within'), 'the call in the series\' words')
  check(not w.said('[Dd]rive%-through'), 'no drive-through said')
  check(window(windowRace):find('PASS-THROUGH', 1, true) ~= nil, 'race control owes a pass-through')
  local plain = game({ sessions = { { 'race', 4 } }, sanctions = { pit_lane_speed = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  plain.start()
  through(plain, 120)
  check(plain.said('Drive%-through: box within'), 'elsewhere: as before')

  local function pace(s, imperial)
    local g = game({ sessions = { { 'race', 4 } }, sanctions = s },
      { sessions = race, cars = { {} }, windows = true, imperial = imperial })
    g.start()
    g.frame(function() g.cars[0].isInPitlane, g.cars[0].speedKmh = true, 60 end)
    g.frame()
    return window(windowPace)
  end
  local us = pace(sanctions)
  check(us:find('Pit road', 1, true) ~= nil, 'the window named after it')
  check(pace({ pit_lane_speed = true }):find('LIMIT 80 KM/H', 1, true) ~= nil, 'elsewhere: km/h')
end)

-- DISC§6.6: the American series do not disqualify a car that ignores the
-- black flag, they stop scoring it; every window says so.
case('a black flag ignored stops the scoring in the American series, and is never said a disqualification', function()
  local function flagged(sanctions)
    local w = game({ sessions = { { 'race', 10 } }, sanctions = sanctions,
      context = { cars = { { name = 'Me', points = 0, position = 1 }, { name = 'Leader', points = 0, position = 2 } },
        pay = { { places = { 10, 6 }, lap_led = 0 } } } },
      { sessions = race, cars = { {}, { name = 'Leader' } }, windows = true })
    w.start()
    through(w, 120)
    w.frame(function() w.cars[0].lapCount = 3 end)
    local owed = window(windowRace)
    w.frame(function()
      for i = 0, 1 do
        w.cars[i].lapCount, w.cars[i].previousLapTimeMs, w.cars[i].isRaceFinished = 10, 90000, true
      end
    end)
    local card = window(windowResult)
    w.wait(5)
    return w, owed, card, window(windowResult)
  end
  local rules = { pit_lane_speed = true, american = true, stock_car = true, black_flag = true, black_flag_stops_scoring = true }
  local w, owed, card, sheet = flagged(rules)
  local flag = w.events('black_flag', 0)[1]
  check(flag and flag.not_scored == true, 'noted for Pit Box')
  check(w.said('Black flag: no longer scored, pit road speed not served'), 'the player told, in stock car\'s words')
  check(owed:find('BLACK FLAG: NOT SCORED', 1, true) ~= nil, 'race control: ' .. owed)
  check(card:find('NOT SCORED', 1, true) ~= nil, 'the card: ' .. card)
  check(sheet:find('NS', 1, true) and sheet:find('Your race: not scored', 1, true), 'the result: ' .. sheet)
  check(not (w.said('[Dd]isqualified') or (owed .. card .. sheet):find('DISQUALIFIED') or sheet:find('DQ')), 'no disqualification')
  rules.black_flag_stops_scoring = nil
  local dq = flagged(rules)
  check(not dq.events('black_flag', 0)[1].not_scored and dq.said('Black flag: disqualified'), 'elsewhere: disqualified')
end)

-- DISC§6.6: the scoring starts again once the penalty is served, the laps run
-- meanwhile lost; the car is never held at its box. After a rolling start the
-- Result counts the racing laps and the winner's time from the green (« 7
-- LAPS » for a race of six, seen on the bench).
case('the penalty served after the black flag, the scoring resumes and the laps run meanwhile are lost', function()
  local w = game({ sessions = { { 'race', 6 } },
    sanctions = { pit_lane_speed = true, american = true, stock_car = true, black_flag = true,
      black_flag_stops_scoring = true, rolling_start = true },
    context = { cars = { { name = 'Me', points = 0, position = 1 }, { name = 'Leader', points = 0, position = 2 } },
      pay = { { places = { 10, 6 }, lap_led = 1 } } } },
    { sessions = race, cars = { {}, { name = 'Leader' } }, windows = true })
  w.start()
  local function lap(n)
    w.frame(function()
      for i = 0, 1 do w.cars[i].lapCount, w.cars[i].previousLapTimeMs = n, n == 1 and 200000 or 90000 end
    end)
  end
  lap(1)
  through(w, 120)
  for n = 2, 4 do lap(n) end
  check(#w.events('black_flag', 0) == 1, 'flagged three laps on')
  check(#w.calledWith('setAINoInput', 0) == 0, 'not held at its box')
  check(window(windowPitboard):find('not%s+scored until') ~= nil, 'the pit board: ' .. window(windowPitboard))
  lap(5)
  check(#w.events('black_flag', 0) == 1, 'flagged once')
  through(w, 60)
  w.frame()
  local back = w.events('scoring_resumed', 0)[1]
  check(back and back.laps_lost == 1, 'the lap run meanwhile is lost')
  check(w.said('Scoring resumes: 1 lap lost'), 'the player told')
  local owed = window(windowRace)
  check(owed:find('1 LAP LOST', 1, true) and not owed:find('NOT SCORED', 1, true), 'race control: ' .. owed)
  lap(6)
  local function finish(i)
    w.frame(function() w.cars[i].lapCount, w.cars[i].previousLapTimeMs, w.cars[i].isRaceFinished = 7, 90000, true end)
  end
  finish(0)
  check(w.said('1 lap lost'), 'said at the finish')
  w.wait(5)
  check(window(windowResult) == '', 'no place said while a car with more laps still runs')
  finish(1)
  check(window(windowResult):find('-1 LAP', 1, true) ~= nil, 'the card: ' .. window(windowResult))
  w.wait(5)
  local sheet = window(windowResult)
  check(sheet:find('6 LAPS', 1, true) ~= nil, 'six racing laps, the formation lap not one: ' .. sheet)
  check(sheet:find("9'00.000", 1, true) ~= nil, 'the winner timed from the green: ' .. sheet)
  check(sheet:find('Your race: 1 lap lost, P2', 1, true) ~= nil, 'behind the car a lap ahead: ' .. sheet)
  check(sheet:find('NS', 1, true) == nil, 'classified')
end)

-- DISC§6.5: the units are the player's, from the game's setting; the series
-- only adds its own in brackets in a message.
case('speeds and distances follow the game\'s unit setting, the series\' in brackets', function()
  local function window_of(s, imperial, behind)
    local g = game({ sessions = { { 'race', 4 } }, sanctions = s },
      { sessions = race, cars = { {} }, windows = true, imperial = imperial })
    g.start()
    g.frame(function() g.cars[0].isInPitlane, g.cars[0].speedKmh = true, 60 end)
    g.frame()
    return window(windowPace)
  end
  local us = { pit_lane_speed = true, american = true, stock_car = true }
  local metric = window_of(us, false)
  check(metric:find('LIMIT 80 KM/H', 1, true) and not metric:find('MPH', 1, true), 'metric setting, American series: km/h: ' .. metric)
  check(metric:find('Pit road: 80 km/h at most (50 mph)', 1, true), 'and the series\' own in brackets: ' .. metric)
  local mph = window_of(us, true)
  check(mph:find('LIMIT 50 MPH', 1, true) and not mph:find('KM/H', 1, true), 'mph setting, American series: mph: ' .. mph)
  check(mph:find('Pit road: 50 mph at most', 1, true) and not mph:find('50 mph at most (', 1, true), 'no bracket where the units agree')
  local gp = window_of({ pit_lane_speed = true }, true)
  check(gp:find('LIMIT 50 MPH', 1, true), 'mph setting, a series in km/h: mph: ' .. gp)
  check(gp:find('Pit lane: 50 mph at most (80 km/h)', 1, true), 'and its own in brackets: ' .. gp)
  check(window_of({ pit_lane_speed = true }, nil):find('LIMIT 80 KM/H', 1, true), 'no setting readable: km/h')

  -- The pace car's speed in the message, the distance in the window.
  local function pace_car(imperial)
    local w = game({ sanctions = { safety_car = {}, american = true } },
      { sessions = race, cars = { {}, {} }, windows = true, imperial = imperial })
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
    return w
  end
  local metric_car = pace_car(false)
  check(metric_car.said('lead, hold 90 km/h %(56 mph%)'), 'the pace car message: km/h, the series\' mph in brackets')
  local mph_car = pace_car(true)
  check(mph_car.said('lead, hold 56 mph') and not mph_car.said('lead, hold 56 mph %('), 'mph: no bracket')
  local text = window(windowPace)
  check(text:find(' ft', 1, true) and not text:find(' m ', 1, true), 'the gap in feet: ' .. text)
end)

case('a caution is said as the series says it, a lapped car takes a free pass', function()
  local cars = { { 4, 0.45, 3 }, { 5, 0.5, 1 }, { 5, 0.3, 2 } }
  local w = underway({ lapped = 'lucky_dog' }, cars, nil, { american = true, stock_car = true })
  w.call()
  check(w.said('^Caution'), 'a caution, not a safety car')
  check(not w.said('[Ss]afety car'), 'no safety car said')
  check(w.said('Free pass: go round to the back of the field'), 'the lapped player takes the free pass')
end)

case('the pit road closes two laps before a stage ends, a pass-through for the car that enters', function()
  local sanctions = { stages = { 0.3 }, safety_car = STOCK, stage_pits_closed_laps = 2, american = true, stock_car = true }
  local w = game({ sanctions = sanctions }, { sessions = race, cars = { {}, {} } })
  w.start()
  pit(w)
  check(#w.events('drive_through', 0) == 0, 'lap 0 of 3: open')
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 1, 1 end)
  w.frame()
  check(w.said('Pit road closed: stage ends in 2 laps'), 'the player told it closed')
  pit(w)
  local called = w.events('drive_through', 0)[1]
  check(called and called.rule == 'pit_lane_closed', 'under green: a pass-through for the closed pit road')
  check(w.said('Pit road closed: stage ending'), 'and the reason')
  w.frame(function() w.cars[0].lapCount, w.cars[1].lapCount = 3, 3 end)
  check(#B.cautions(w) == 1, 'the stage ends on lap 3')
  check(w.said('Stage 1 over, pit road open'), 'the stage break says the pit road is open')
  pit(w)
  check(#w.events('drive_through', 0) == 1, 'a stop at the stage break is possible')
end)

case('a caution closes the pit road, open to the lead lap first, then to the lapped cars', function()
  -- The player a lap down, close behind the second; the leader and the second on the lead lap.
  local cars = { { 4, 0.498, 3 }, { 5, 0.5, 1 }, { 5, 0.4995, 2 } }
  local w = underway(STOCK, cars, nil, { american = true, stock_car = true })
  w.call()
  -- The leader over the line (the counter ticks at the spline's start) with the pack on its tail.
  w.frame(function()
    w.cars[1].lapCount, w.cars[1].splinePosition = 6, 0
    w.cars[2].splinePosition, w.cars[0].splinePosition = 0.9995, 0.998
  end)
  w.frame()
  check(w.said('Pit road open: lead lap first'), 'the player told: open, the lead lap first')
  pit(w)
  -- Under caution the penalty is the tail of the field: a lapped car is there already.
  check(w.said('Pit road closed to lapped cars') and #w.events('drive_through', 0) == 0, 'a lapped car in before the lead lap: told, nothing to give back')
  w.frame(function() w.cars[2].lapCount, w.cars[2].splinePosition = 6, 0.0005 end)
  w.frame()
  check(w.said('Pit road open$'), 'then open to all')
  pit(w)
  check(#w.events('drive_through', 0) == 0, 'the lead lap over the line: no penalty')
end)

case('IndyCar keeps drive-through and pit lane in mph, the stock car says pass-through and pit road', function()
  local function said(series)
    local more = { american = true, stock_car = series == 'stock' or nil, pit_lane_speed = true }
    local w = game({ sessions = { { 'race', 4 } }, sanctions = more }, { sessions = race, cars = { {}, {} }, windows = true })
    w.start()
    through(w, 120)
    -- What was said, kept: the next game replaces the app's windows.
    local texts = {}
    for _, m in ipairs(package.loaded.windows.said) do texts[#texts + 1] = m.text end
    return function(pattern)
      for _, t in ipairs(texts) do
        if t:find(pattern) then return true end
      end
      return false
    end
  end
  local indy, stock = said('indy'), said('stock')
  check(indy('Speeding in the pit lane: drive%-through') and indy('^Drive%-through: box within'),
    'IndyCar: speeding in the pit lane, a drive-through')
  check(not indy('[Pp]it road') and not indy('[Pp]ass%-through'), 'IndyCar: neither pit road nor pass-through')
  check(stock('Speeding on pit road: pass%-through'), 'stock car: speeding on pit road, a pass-through')
  check(not stock('in the pit') and not stock('Pit lane'), 'stock car: no pit lane said')
  local board = game({ sessions = { { 'race', 4 } }, sanctions = { american = true, pit_lane_speed = true } },
    { sessions = race, cars = { {} }, windows = true, imperial = true })
  board.start()
  board.frame(function() board.cars[0].isInPitlane, board.cars[0].speedKmh = true, 60 end)
  board.frame()
  local pace = window(windowPace)
  check(pace:find('LIMIT 50 MPH', 1, true) and pace:find('Pit lane', 1, true), 'IndyCar: mph, the pit lane window: ' .. pace)
  -- Both say a caution and a pace car.
  local cars = { { 5, 0.5, 2 }, { 5, 0.6, 1 }, { 5, 0.4, 3 } }
  local w = underway({}, cars, nil, { american = true })
  w.call()
  check(w.said('^Caution') and not w.said('[Ss]afety car'), 'IndyCar: a caution')
end)

case('speeding on the pit road at a stage break, or entering it before it opens: the tail of the field', function()
  local cars = { { 2, 0.5, 2 }, { 2, 0.6, 1 }, { 2, 0.4, 3 }, { 2, 0.3, 4 } }
  local stage = { stages = { 0.3 }, safety_car = STOCK, stage_ends_at_caution_laps = 2, pit_lane_speed = true,
    american = true, stock_car = true }
  local w = underway(STOCK, cars, nil, stage)
  w.frame(function() w.cars[3].speedKmh = 0 end)
  w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
  check(w.said('Stage 1 over'), 'the stage ended by the caution')
  through(w, 120)
  check(w.said('Speeding on pit road: tail of the field'), 'the alert says the tail, not a pass-through')
  check(not w.said('Speeding on pit road: pass'), 'no pass-through in the alert')
  check(w.said('Go to the tail of the field: let 1 car by'), 'told how many cars to let by, the stopped one not counted')
  check(#w.events('drive_through', 0) == 0, 'nothing to serve')

  -- Into the pit road before it opens, behind the pace car.
  local closed = underway(STOCK, { { 5, 0.5, 2 }, { 5, 0.6, 1 }, { 5, 0.4, 3 } }, nil,
    { american = true, stock_car = true })
  closed.call()
  pit(closed)
  check(closed.said('Pit road closed under the pace car'), 'the road is closed: told')
  check(closed.said('Go to the tail of the field: let 1 car by'), 'and sent to the tail')
  check(#closed.events('drive_through', 0) == 0, 'no pass-through for it')
end)

-- DISC§6.6: under caution a pit road fault costs the place, not a pass-through.
case('a pit road fault under caution: the tail of the field, a pass-through at the green if not taken', function()
  local more = { american = true, stock_car = true, pit_lane_speed = true }
  -- The player second, behind the leader; two cars behind them on the lap, one a lap down.
  local cars = { { 5, 0.5, 2 }, { 5, 0.6, 1 }, { 5, 0.4, 3 }, { 5, 0.3, 4 }, { 4, 0.2, 5 } }
  local function fault()
    local w = underway(STOCK, cars, nil, more)
    w.call()
    through(w, 120)
    return w
  end
  local function green(w) w.frame(function() w.cars[1].lapCount = 8 end) end
  local w = fault()
  check(w.said('Go to the tail of the field: let 2 cars by'), 'told how many cars to let by, the lapped one not counted')
  check(#w.events('drive_through', 0) == 0, 'no pass-through under caution')
  check(#w.events('tail_of_field', 0) == 1, 'the order is noted')
  green(w)
  local called = w.events('drive_through', 0)[1]
  check(#w.events('green', 0) == 1 and called and called.rule == 'tail_of_field', 'two cars still behind at the green: a pass-through')

  -- Let by: the player behind both.
  local ok = fault()
  ok.frame(function() ok.cars[0].splinePosition = 0.25 end)
  green(ok)
  check(#ok.events('green', 0) == 1 and #ok.events('drive_through', 0) == 0, 'at the tail at the green: free')

  -- A car stopped on the track and one in the pit road are not counted.
  local out = fault()
  out.frame(function() out.cars[2].speedKmh, out.cars[3].isInPitlane = 0, true end)
  green(out)
  check(#out.events('green', 0) == 1 and #out.events('drive_through', 0) == 0, 'stopped and pitted cars are not counted')

  -- The AI are not judged: none gets a pass-through for the same fault.
  local ai = underway(STOCK, cars, nil, more)
  ai.call()
  ai.frame(function() ai.cars[1].isInPitlane, ai.cars[1].speedKmh = true, 120 end)
  ai.frame(function() ai.cars[1].isInPitlane, ai.cars[1].speedKmh = false, 150 end)
  check(#ai.events('drive_through', 1) == 0 and #ai.calledWith('setAIPitStopRequest', 1) == 0, 'the AI are not sanctioned')
end)

case('a natural caution within the last laps of a stage ends it where it comes out', function()
  local sanctions = { stages = { 0.3 }, safety_car = STOCK, stage_ends_at_caution_laps = 2, american = true, stock_car = true }
  local function incident(laps)
    local w = underway(STOCK, { { laps, 0.5, 1 }, { laps, 0.4, 2 }, { laps, 0.3, 3 } }, nil, sanctions)
    w.frame(function() w.cars[2].speedKmh = 0 end)
    w.frame(function() w.sim.currentSessionTime = w.sim.currentSessionTime + 11000 end)
    return w
  end
  local near = incident(2)
  local called = near.events('safety_car', 0)[1]
  check(called and called.reason == 'stage' and called.stage == 1, 'lap 2 of a stage ending on lap 3: it ends there')
  check(near.said('Stage 1 over, pit road open'), 'with the pit road open')
  local far = incident(0)
  check(far.events('safety_car', 0)[1].reason == 'incident', 'three laps from the end: an ordinary caution')
end)

case('a penalty on the pit board says what it is for and how many laps remain', function()
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { pit_lane_speed = true, black_flag = true, american = true, stock_car = true } },
    { sessions = race, cars = { {}, {} }, windows = true })
  w.start()
  through(w, 120)
  w.frame(function() w.cars[0].lapCount = 1 end)
  local board = window(windowPitboard)
  check(board:find('Pass-through: pit road', 1, true) and board:gsub('\n', ' '):find('within 2 laps', 1, true),
    'the reason and the laps left: ' .. board)
  check(board:find('...', 1, true) == nil, 'on two lines, none cut short: ' .. board)
end)
