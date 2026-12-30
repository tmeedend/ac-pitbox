-- The bench's cases for what the windows show of the season and of the
-- period's TV (DISC§6.5): the look, the TV moments over the picture, the
-- windows away while the player watches, the band, the final result. Run by
-- `referee-bench.lua`, with its helpers.

local h = ...
local CONTEXT, STOP_1998, case, check = h.CONTEXT, h.STOP_1998, h.case, h.check
local game, race, stand_in, window = h.game, h.race, h.stand_in, h.window
local SessionType = stand_in.SessionType

case('the windows take the look of the season, and the player chooses the immersion', function()
  local function look(discipline, season)
    local context = { cars = CONTEXT.cars, pay = CONTEXT.pay, discipline = discipline, season = season }
    local w = game({ sessions = { { 'race', 4 } }, context = context, sanctions = {} },
      { sessions = race, cars = { {}, {} }, windows = true })
    w.start()
    return window(windowSettings):match('Look: ([^\n]*)'), w
  end
  check(look('grand_prix', 1991) == 'Grand Prix to 1993', 'a Grand Prix of 1991: ' .. tostring(look('grand_prix', 1991)))
  check(look('grand_prix', 1998) == 'Grand Prix 1994-2003', 'a Grand Prix of 1998')
  check(look('grand_prix', 2021) == 'Modern', 'a Grand Prix of today')
  check(look('touring', 1991) == 'Modern', 'another discipline has no era of its own yet')
  check(look(nil, nil) == 'Modern', 'a job from before the look')
  local _, w = look('grand_prix', 1991)
  window(windowSettings, 'Period TV')
  w.frame()
  local texts = window(windowSettings)
  check(texts:find('Immersion', 1, true) ~= nil, 'the choice is in the settings')
  local radios = {}
  for _, item in ipairs(stand_in.draw(windowSettings)) do
    if item[1] == 'radio' then radios[item[2]] = item[3] end
  end
  check(radios['Period TV'] == 1 and radios.Driver == 0, 'the period TV chosen, and kept')
end)

-- DISC§6.5: the period TV moments, over the picture while the player
-- watches. Three cars on the road: Rival leads, the player second, Third.
local function broadcast(season, opts)
  opts = opts or {}
  local context = {
    cars = { { name = 'Me', points = 0, position = 1 }, { name = 'Ayrton Rival', points = 0, position = 2, color = opts.color },
      { name = 'Nigel Third', points = 0, position = 3 } },
    pay = { { places = { 10, 6, 4, 3, 2, 1 }, lap_led = 0 } },
    discipline = 'grand_prix', season = season,
  }
  local stored = { immersion = opts.immersion or 'tv' }
  for k, v in pairs(opts.stored or {}) do stored[k] = v end
  local w = game({ sessions = { { 'race', 4 } }, context = context, sanctions = opts.sanctions or {} },
    { sessions = race, cars = { {}, { name = 'Ayrton Rival' }, { name = 'Nigel Third' } }, windows = true,
      stored = stored })
  w.start()
  w.frame(function()
    w.cars[1].racePosition, w.cars[0].racePosition, w.cars[2].racePosition = 1, 2, 3
    for i = 0, 2 do w.cars[i].speedKmh = 200 end
    w.cars[1].splinePosition, w.cars[0].splinePosition, w.cars[2].splinePosition = 0.03, 0.02, 0.0
    w.sim.cameraMode = opts.camera or 3
  end)
  return w
end
local function screenTexts() return window(script.fullscreenTV) end
-- A car over the line: a lap more, in `ms`.
local function lap(w, i, ms)
  w.frame(function()
    w.cars[i].lapCount = w.cars[i].lapCount + 1
    w.cars[i].previousLapTimeMs = ms
    if w.cars[i].bestLapTimeMs == 0 or ms < w.cars[i].bestLapTimeMs then w.cars[i].bestLapTimeMs = ms end
  end)
end

case('period TV from 1994: the running order at the leader\'s line, then the duel at the player\'s', function()
  local w = broadcast(1998)
  lap(w, 1, 91442)
  local order = screenTexts()
  check(order:find('LAP 2 / 10', 1, true) and order:find('RIVAL', 1, true) and order:find('THIRD', 1, true),
    'the order with the lap: ' .. order)
  check(order:find('1:31.442', 1, true) ~= nil, 'the leader\'s last lap: ' .. order)
  lap(w, 0, 91800)
  local duel = screenTexts()
  check(duel:find('RIVAL', 1, true) and duel:find('YOU', 1, true), 'the two in the duel: ' .. duel)
  check(duel:find('0.900', 1, true) ~= nil, 'the gap at the line, 50 m at 200 km/h: ' .. duel)
  check(not duel:find('LAP 2', 1, true), 'never with the running order: ' .. duel)
  w.wait(6.5)
  check(screenTexts():find('LAP 2 / 10', 1, true) ~= nil, 'the order after the duel: ' .. screenTexts())
  w.wait(9)
  check(screenTexts() == '', 'then nothing: ' .. screenTexts())
end)

case('period TV: no duel when the cars are apart, nothing while driving or with the driver\'s immersion', function()
  local w = broadcast(1998)
  w.frame(function() w.cars[1].splinePosition, w.cars[2].splinePosition = 0.2, 0.8 end)
  w.wait(9)
  lap(w, 0, 91800)
  check(not screenTexts():find('YOU', 1, true), 'a second and more to both: no duel: ' .. screenTexts())
  local driving = broadcast(1998, { camera = 0 })
  lap(driving, 1, 91442)
  check(screenTexts() == '', 'from the car: nothing: ' .. screenTexts())
  driving.frame(function() driving.sim.cameraMode = 3 end)
  check(screenTexts():find('RIVAL', 1, true) ~= nil, 'the camera on the track: the order shows')
  local driver = broadcast(1998, { immersion = 'driver' })
  lap(driver, 1, 91442)
  check(screenTexts() == '', 'the driver\'s immersion: nothing: ' .. screenTexts())
end)

-- DISC§6.5: today's television, for the seasons since 2004.
case('modern TV: the tower, the battle under a second, the fastest lap', function()
  local w = broadcast(2026, { color = '#12ab34' })
  w.cars[1].tyre, w.cars[2].tyre = 'S', 'H'
  w.frame()
  local screen = screenTexts():gsub('\n', ' ')
  for _, s in ipairs({ 'LAP 1/10', 'INTERVAL', 'RIV', 'LEADER', 'YOU', '+0.900', 'THI' }) do
    check(screen:find(s, 1, true) ~= nil, s .. ' on the tower: ' .. screen)
  end
  check(not screen:find('P2', 1, true), 'no battle on the first lap: ' .. screen)
  local colors = {}
  for _, item in ipairs(stand_in.draw(script.fullscreenTV)) do
    if item[1] == 'rect' then colors[item[6]] = true end
  end
  check(colors['rgba(18,171,52,1.00)'], 'the colour of the driver\'s team in the championship')
  for i = 0, 2 do lap(w, i, 91442 + i * 100) end
  screen = screenTexts():gsub('\n', ' ')
  check(screen:find('P1 RIVAL', 1, true) and screen:find('P2 YOU', 1, true), 'the battle for the lead: ' .. screen)
  check(screen:find('FASTEST LAP', 1, true) and screen:find('1:31.442', 1, true), 'the fastest lap: ' .. screen)
  w.frame(function() w.cars[1].splinePosition = 0.2 end)
  w.wait(7)
  screen = screenTexts():gsub('\n', ' ')
  check(not screen:find('P2 YOU', 1, true) and not screen:find('FASTEST', 1, true), 'apart: the tower alone: ' .. screen)
  w.frame(function() w.cars[2].isInPitlane = true end)
  check(screenTexts():find('IN PIT', 1, true) ~= nil, 'a car in the pits')
  w.frame(function() w.sim.cameraMode = 0 end)
  check(screenTexts() == '', 'back in the car: nothing over the picture')
end)

case('modern TV: race control\'s word in its band, the tower\'s header yellow under the safety car', function()
  local w = broadcast(2026, { sanctions = { safety_car = {} } })
  package.loaded.windows.tell('Drive-through: box within 3 laps', 'bad', { said = 'Drive-through' })
  w.frame()
  local screen = screenTexts():gsub('\n', ' ')
  check(screen:find('RACE CONTROL', 1, true) and screen:find('YOU · DRIVE-THROUGH', 1, true), 'the band: ' .. screen)
  check(not w.windows.alert.open, 'not the alert')
  w.wait(7)
  ui.button = function() return true end
  windowMain()
  ui.button = nil
  w.frame()
  screen = screenTexts():gsub('\n', ' ')
  check(screen:find('SAFETY CAR', 1, true) and not screen:find('INTERVAL', 1, true), 'the header: ' .. screen)
  check(not screen:find('P2 YOU', 1, true), 'no battle behind it: ' .. screen)
end)

case('modern TV: the final result in the same look, the tower gone', function()
  local w = broadcast(2026)
  for _, i in ipairs({ 1, 0, 2 }) do
    w.frame(function() w.cars[i].lapCount, w.cars[i].previousLapTimeMs, w.cars[i].isRaceFinished = 10, 90000, true end)
    w.wait(1.5)
  end
  local screen = screenTexts():gsub('\n', ' ')
  check(screen:find('FINAL RESULT', 1, true) and screen:find('RIVAL', 1, true) and screen:find('YOU', 1, true), 'the sheet: ' .. screen)
  check(not screen:find('INTERVAL', 1, true), 'and no tower: ' .. screen)
  check(screen:find('10 LAPS', 1, true) and screen:find('PTS', 1, true), 'the laps and the points: ' .. screen)
  check(not screen:find('—', 1, true), 'none of the 1994 sheet\'s nations: ' .. screen)
end)

case('modern TV: a field longer than the tower keeps the player\'s line, an older season of no era has none', function()
  local cars, entries = {}, {}
  for k = 1, 20 do
    cars[k], entries[k] = { name = 'Driver ' .. k, points = 0, position = k }, { name = 'Name' .. string.char(64 + k) }
  end
  local function field(discipline, season)
    local w = game({ sessions = { { 'race', 4 } }, context = { cars = cars, pay = {}, discipline = discipline, season = season },
      sanctions = {} }, { sessions = race, cars = entries, windows = true, stored = { immersion = 'tv' } })
    w.start()
    w.frame(function()
      w.sim.cameraMode = 3
      for i = 0, 19 do w.cars[i].racePosition = i == 0 and 15 or i < 15 and i or i + 1 end
    end)
    return screenTexts():gsub('\n', ' ')
  end
  local screen = field('gt', 2024)
  check(screen:find('15 YOU', 1, true) and screen:find('+ 9 MORE', 1, true), 'eleven lines, the player\'s the last: ' .. screen)
  check(field('touring', 1991) == '', 'a touring season of 1991: no television of its time yet')
end)

case('period TV before 1994: the lap, names only, the filmed driver, the fastest lap', function()
  local w = broadcast(1991)
  local caption = screenTexts()
  check(caption:find('YOU', 1, true) and caption:find('CAR 1', 1, true), 'the filmed driver named: ' .. caption)
  w.wait(6)
  lap(w, 1, 91442)
  local texts = screenTexts()
  check(texts:find('LAP 2', 1, true) and not texts:find('/ 10', 1, true), 'the lap alone: ' .. texts)
  check(texts:find('RIVAL', 1, true) and texts:find('THIRD', 1, true), 'the order: ' .. texts)
  check(texts:find('FASTEST LAP', 1, true) and texts:find('RIVAL  1:31.442', 1, true), 'the fastest lap: ' .. texts)
  lap(w, 0, 91800)
  check(not screenTexts():find('0.900', 1, true), 'no live gap, no duel: ' .. screenTexts())
  w.frame(function() w.sim.focusedCar = 2 end)
  check(screenTexts():find('CAR 3', 1, true) ~= nil, 'the camera on another car: its caption: ' .. screenTexts())
end)

case('period TV: the final result, the season\'s points and what Pit Box adds', function()
  local w = broadcast(1991)
  -- The player over the line before the winner (a car the game finishes on time).
  for _, i in ipairs({ 0, 1, 2 }) do
    w.frame(function()
      w.cars[i].lapCount = 10
      w.cars[i].previousLapTimeMs = 90000
      w.cars[i].isRaceFinished = true
    end)
    w.wait(1.5)
  end
  local result = screenTexts()
  check(result:find('FINAL RESULT', 1, true) and result:find('10 LAPS', 1, true), 'the sheet: ' .. result)
  check(result:find('RIVAL', 1, true) and result:find('ITA', 1, true), 'the winner and his nation: ' .. result)
  check(result:find("1'30.000", 1, true) ~= nil, 'the winner\'s race time, his laps summed: ' .. result)
  check(result:find('+6 PTS', 1, true) and result:find('no penalty', 1, true),
    'second pays 6 in 1991, and no penalty: ' .. result)
  local first, second = result:find('RIVAL', 1, true), result:find('YOU', 1, true)
  check(first and second and first < second, 'in the game\'s order: ' .. result)
  w.frame(function() w.sim.cameraMode = 0 end)
  check(screenTexts() == '', 'back in the car: nothing over the picture')
end)

-- DISC§6.5: the driver's windows step aside during a TV moment.
local function camera(w, mode) w.frame(function() w.sim.cameraMode = mode end) end
local function opacity(items)
  for _, it in ipairs(items) do
    if it[1] == 'rect' then return tonumber(it[6]:match(',([%d.]+)%)$')) end
  end
end

case('a TV moment hides the driver\'s windows, which come back at their place, fading in', function()
  local w = broadcast(1998, { camera = 0, sanctions = { mandatory_stop = STOP_1998 }, stored = { strip = 'never' } })
  lap(w, 0, 91800)
  w.frame()
  local stop, board, rc = w.windows.stop, w.windows.pitboard, w.windows.race
  -- Race control is the player's to open.
  rc.open = true
  check(stop.open and board.open and rc.open, 'from the car: the stop, the pit board, race control open')
  stop.x, stop.y = 640, 410
  camera(w, 3)
  check(not stop.open and not board.open, 'the track camera: the driving windows away')
  check(not rc.open and not w.windows.standings.open, 'race control and the championship away too')
  w.wait(2)
  camera(w, 0)
  check(stop.open and board.open and rc.open, 'the camera back in the car: they are back')
  check(stop.x == 640 and stop.y == 410, 'at the place the player gave: ' .. stop.x .. ',' .. stop.y)
  local first = opacity(stand_in.draw(windowStop))
  w.wait(0.5)
  local later = opacity(stand_in.draw(windowStop))
  check(first and later and first < later, 'fading in: ' .. tostring(first) .. ' then ' .. tostring(later))
end)

case('a window the player closed stays closed after a TV moment, and the setting off hides nothing', function()
  local w = broadcast(1998, { camera = 0, sanctions = { mandatory_stop = STOP_1998 }, stored = { strip = 'never' } })
  lap(w, 0, 91800)
  w.frame()
  w.windows.pitboard.open = false
  camera(w, 3)
  camera(w, 0)
  check(not w.windows.pitboard.open and w.windows.stop.open, 'only what showed comes back')
  local off = broadcast(1998, { camera = 0, sanctions = { mandatory_stop = STOP_1998 },
    stored = { tv_hide = false, strip = 'never' } })
  lap(off, 0, 91800)
  camera(off, 3)
  check(off.windows.stop.open and off.windows.pitboard.open, 'the setting off: the windows stay')
  local driver = broadcast(1998, { camera = 0, immersion = 'driver', sanctions = { mandatory_stop = STOP_1998 } })
  camera(driver, 3)
  check(driver.windows.stop.open, 'the driver\'s immersion: no TV moment, nothing hidden')
end)

case('during a TV moment a penalty shows in the period band, what can wait waits', function()
  local w = broadcast(1998)
  w.wait(4)
  local windows = package.loaded.windows
  windows.tell('Mandatory stop: window open, 1 stop(s)', 'warn')
  windows.tell('Stop-go 10 s: box within 3 laps', 'bad', { said = '10 s stop-go' })
  w.frame()
  local screen = screenTexts()
  check(screen:find('YOU', 1, true) and screen:find('10 S STOP-GO', 1, true), 'the band: ' .. screen)
  check(not w.windows.alert.open, 'not in the modern alert')
  check(not screen:find('MANDATORY', 1, true), 'the stop window\'s news waits: ' .. screen)
  windows.tell('Safety car: hold your place', 'warn', { said = 'Safety car', all = true })
  w.wait(6.5)
  screen = screenTexts()
  check(screen:find('SAFETY CAR', 1, true) and not screen:find('YOU', 1, true), 'a flag, for everyone: ' .. screen)
  w.wait(5)
  camera(w, 0)
  check(w.windows.alert.open and window(windowAlert):find('window open', 1, true) ~= nil,
    'back in the car, what waited shows: ' .. window(windowAlert))
  local modern = broadcast(2021, { immersion = 'driver' })
  modern.wait(4)
  package.loaded.windows.tell('Stop-go 10 s: box within 3 laps', 'bad', { said = '10 s stop-go' })
  modern.frame()
  check(screenTexts() == '' and modern.windows.alert.open, 'the driver\'s immersion: the alert as ever')
end)

case('the final result from the car in a window, from the TV on the period sheet, never both', function()
  local w = broadcast(1991, { camera = 0 })
  for _, i in ipairs({ 1, 0, 2 }) do
    w.frame(function()
      w.cars[i].lapCount = 10
      w.cars[i].previousLapTimeMs = 90000
      w.cars[i].isRaceFinished = true
    end)
  end
  w.frame()
  local sheet = window(windowResult)
  check(w.windows.result.open and sheet:find('FINAL RESULT', 1, true), 'from the car, the window: ' .. sheet)
  check(sheet:find('+6 PTS', 1, true) and sheet:find('no penalty', 1, true), 'the points and the verdict: ' .. sheet)
  check(screenTexts() == '', 'no period sheet from the car')
  camera(w, 3)
  check(not w.windows.result.open and screenTexts():find('FINAL RESULT', 1, true), 'from the TV, the period sheet only')
  camera(w, 0)
  check(w.windows.result.open, 'back in the car, the window again')
end)

-- The bench's own trouble (seen there): after the flag the windows were no
-- longer hidden, the period sheet and the cockpit's result side by side.
case('over the line, the track camera still hides every window and the cockpit\'s result', function()
  local w = broadcast(1998, { camera = 0 })
  local function finish(i, ms) w.frame(function()
    w.cars[i].lapCount, w.cars[i].previousLapTimeMs, w.cars[i].isRaceFinished = 10, ms, true
  end) end
  finish(1, 90000)
  w.wait(1.1)
  finish(0, 90000)
  w.wait(0.5)
  finish(2, 90000)
  w.frame()
  check(w.windows.result.open and not w.windows.pitboard.open, 'over the line: the result, the pit board closed')
  local sheet = window(windowResult)
  check(sheet:find('+1.1', 1, true) ~= nil, 'the gap between the two crossings: ' .. sheet)
  check(sheet:find('+1.6', 1, true) ~= nil, 'the third behind the second, never before: ' .. sheet)
  package.loaded.windows.tell('Race over: P2 on the road', 'info')
  w.frame()
  camera(w, 3)
  local open = {}
  for id, s in pairs(w.windows) do if s.open and id ~= 'settings' then open[#open + 1] = id end end
  check(#open == 0, 'the track camera after the flag: no window, found ' .. table.concat(open, ', '))
  check(screenTexts():find('FINAL RESULT', 1, true) ~= nil, 'the period sheet alone')
end)

-- DISC§6.6: over the line, the player's penalty shows alone, then the
-- sheet as Pit Box will classify it, on the TV as in the car.
case('over the line, the penalty card first, then the order corrected by it', function()
  local function race60(camera)
    local w = broadcast(1998, { camera = camera, sanctions = { track_limits = { warnings = 0, seconds = 60 } } })
    w.frame(function() w.cars[0].wheelsOutside = 4 end)
    w.frame(function() w.cars[0].wheelsOutside = 0 end)
    local function finish(i, position) w.frame(function()
      w.cars[i].lapCount, w.cars[i].previousLapTimeMs, w.cars[i].isRaceFinished = 10, 90000, true
      w.cars[i].racePosition = position
    end) end
    finish(0, 1)
    w.wait(1.1)
    finish(1, 2)
    w.wait(0.5)
    finish(2, 3)
    w.frame()
    return w
  end
  local w = race60(0)
  local sheet = window(windowResult)
  check(sheet:find('YOUR PENALTY', 1, true) and sheet:find('+1 MIN', 1, true), 'the card in the car: ' .. sheet)
  check(sheet:find('Rival', 1, true) == nil, 'alone, the sheet after it')
  w.wait(4)
  sheet = window(windowResult)
  -- First on the road, a minute added: behind both, who crossed within it.
  local third, me = sheet:find('Third', 1, true), sheet:find('You', 1, true)
  check(third and me and third < me, 'the player dropped behind both: ' .. sheet)
  check(sheet:find('+58.880', 1, true) ~= nil, 'the gap with the minute: ' .. sheet)
  check(sheet:find('+60 s added, P3', 1, true) and sheet:find('+4 PTS', 1, true), 'P3 paid as P3: ' .. sheet)
  local tv = race60(3)
  check(screenTexts():find('YOU', 1, true) and screenTexts():find('+1 MIN', 1, true), 'the card on the TV: ' .. screenTexts())
  tv.wait(4)
  check(screenTexts():find('FINAL RESULT', 1, true) ~= nil, 'then the period sheet')
end)

-- DISC§6.6: a player dropped behind the first six by a penalty sees the car
-- just ahead of them too: no hole in the places (seen on the bench, AI 6
-- missing at P7 every race).
case('over the line, a player beyond the first six sees the car just ahead', function()
  local cars, names = { {} }, { { name = 'Me', points = 0, position = 1 } }
  for i = 1, 7 do
    cars[#cars + 1] = { name = 'Car ' .. i }
    names[#names + 1] = { name = 'Car ' .. i, points = 0, position = i + 1 }
  end
  local w = game({ sessions = { { 'race', 4 } }, sanctions = { track_limits = { warnings = 0, seconds = 60 } },
    context = { cars = names, pay = { { places = { 10, 6, 4, 3, 2, 1 }, lap_led = 0 } }, discipline = 'grand_prix', season = 1998 } },
    { sessions = race, cars = cars, windows = true, stored = { immersion = 'tv' } })
  w.start()
  w.frame(function() for i = 0, 7 do w.cars[i].racePosition, w.cars[i].speedKmh = i + 1, 200 end end)
  w.frame(function() w.cars[0].wheelsOutside = 4 end)
  w.frame(function() w.cars[0].wheelsOutside = 0 end)
  for i = 0, 7 do
    w.frame(function()
      w.cars[i].lapCount, w.cars[i].previousLapTimeMs, w.cars[i].isRaceFinished = 10, 90000, true
    end)
    w.wait(0.5)
  end
  w.wait(5)
  local sheet = window(windowResult)
  check(sheet:find('Car 6', 1, true) and sheet:find('Car 7', 1, true) and sheet:find('You', 1, true),
    'the sixth, the car ahead, the player: ' .. sheet)
  check(sheet:find('Car 7', 1, true) < sheet:find('You', 1, true), 'in their order: ' .. sheet)
end)

-- DISC§6.5: the default layout, at the default scale (100 %, the player
-- choosing their own as for any app): no window over another that shows at
-- the same time, each at the size of what it draws.
local function overlaps(w)
  local found, ids = {}, {}
  for id, s in pairs(w.windows) do
    if s.open and id ~= 'settings' and id ~= 'main' and id ~= 'test' then ids[#ids + 1] = id end
  end
  table.sort(ids)
  for a = 1, #ids do
    for b = a + 1, #ids do
      local r, o = w.windows[ids[a]], w.windows[ids[b]]
      if not (r.x >= o.x + o.w or o.x >= r.x + r.w or r.y >= o.y + o.h or o.y >= r.y + r.h) then
        found[#found + 1] = string.format('%s %d,%d %dx%d over %s %d,%d %dx%d', ids[a], r.x, r.y, r.w, r.h,
          ids[b], o.x, o.y, o.w, o.h)
      end
    end
  end
  return table.concat(found, '; '), table.concat(ids, ' ')
end
case('the default layout loaded from the settings keeps the scales the player chose', function()
  local w = broadcast(2021, { camera = 0, stored = { scale = 1.67, scale_race = 1.5 } })
  local race = w.windows.race
  local wide = race.w
  race.x, race.y = 5, 700
  window(windowSettings, 'Load the default layout')
  w.frame()
  check(w.storage.scale == 1.67 and w.storage.scale_race == 1.5, 'scales kept: ' .. w.storage.scale .. ', ' .. w.storage.scale_race)
  check(race.w == wide and race.y == 18 and math.abs(race.x + race.w / 2 - 960) < 1,
    'race control back at its place, its size kept: ' .. race.x .. ',' .. race.y .. ' ' .. race.w .. ' wide')
end)

-- Seen in the game: grown by its slider, a window left the default layout,
-- and only loading it again put it back.
local function places(w)
  local list = {}
  for id, s in pairs(w.windows) do
    list[#list + 1] = string.format('%s %.0f,%.0f %.0fx%.0f', id, s.x, s.y, s.w, s.h)
  end
  table.sort(list)
  return table.concat(list, ' | ')
end
case('a window never moved keeps its place in the default layout at any scale', function()
  local w = broadcast(2021, { camera = 0 })
  w.wait(1)
  for _, scale in ipairs({ 120, 150, 200, 80 }) do
    window(windowSettings, '##all=' .. scale)
    w.wait(0.5)
    local grown = places(w)
    window(windowSettings, 'Load the default layout')
    w.frame()
    check(grown == places(w), 'at ' .. scale .. ' %: ' .. grown .. ' / the layout: ' .. places(w))
  end
end)

case('a window the player moved is not put back in the default layout by its scale, until they load it', function()
  local w = broadcast(2021, { camera = 0 })
  local s = w.windows.standings
  s.open = true
  w.wait(1)
  s.x, s.y = 40, 60
  w.wait(1)
  window(windowSettings, '##all=150')
  w.wait(1)
  check(s.x == 40 and s.y == 60, 'where the player put it: ' .. s.x .. ',' .. s.y)
  check(w.storage.home_standings == false, 'known as moved the next session too')
  window(windowSettings, 'Load the default layout')
  w.frame()
  window(windowSettings, '##all=200')
  w.wait(1)
  check(s.x + s.w == 1902 and s.y == 18, 'back in the layout, and kept there: ' .. s.x .. '+' .. s.w .. ',' .. s.y)
end)

-- Asked after two trials in the game: in the middle, it hid the road.
case('the pace window stands on the right, in the pit lane as on the track', function()
  local w = broadcast(2021, { camera = 0, sanctions = { pit_lane_speed = true, safety_car = {} } })
  local s, car = w.windows.pace, w.cars[0]
  w.frame(function() car.isInPitlane, car.speedKmh = true, 60 end)
  w.wait(1)
  check(s.open and s.x + s.w == 1902, 'in the pit lane: ' .. s.x .. '+' .. s.w)
  w.frame(function() car.isInPitlane = false end)
  package.loaded.pacing.request()
  w.wait(1)
  check(s.open and s.x + s.w == 1902, 'behind the safety car: ' .. s.x .. '+' .. s.w)
end)

case('the windows let the road show through, but for a season with a look of its own', function()
  local theme = require('theme')
  check(theme.pick({ discipline = 'grand_prix', season = 2005 }, 'driver').colors.bg.mult <= 0.5, 'today\'s look')
  check(theme.pick(nil, 'driver').colors.bg.mult <= 0.5, 'without a season')
  check(theme.pick({ discipline = 'grand_prix', season = 1998 }, 'driver').colors.bg.mult > 0.9, 'an era keeps its own')
  check(theme.pick({ discipline = 'grand_prix', season = 2005 }, 'driver').colors.txt ~= nil, 'the other colours unchanged')
end)

-- DISC§9.2: the game starts a race after a qualifying run alone; the
-- player drove it without knowing it counted for nothing.
case('the race the game starts after a qualifying alone says to leave the game, and is not judged', function()
  local w = game({ sessions = { { 'qualifying', 1 } }, sanctions = { track_limits = { warnings = 0, seconds = 5 }, pit_lane_speed = true } },
    { sessions = { { type = SessionType.Qualify }, { type = SessionType.Race, laps = 1 } }, cars = { {}, {} }, windows = true })
  local car = w.cars[0]
  w.frame(function() w.sim.isSessionStarted, w.sim.sessionTimeLeft = true, 1000 end)
  check(not screenTexts():find('LEAVE THE GAME', 1, true), 'nothing during the qualifying')
  w.frame(function() w.sim.sessionTimeLeft, car.lapCount = 0, 3 end)
  w.frame(function() car.lapCount = 4 end)
  check(w.said('Leave the game now'), 'said as soon as the qualifying is over')
  w.nextSession(1, w.sessions, { {}, {} })
  car = w.cars[0]
  w.start()
  local events = #w.journal.events
  for _ = 1, 3 do
    w.frame(function() car.wheelsOutside = 4 end)
    w.frame(function() car.wheelsOutside = 0 end)
  end
  w.frame(function() car.isInPitlane, car.speedKmh = true, 150 end)
  w.wait(10)
  local said = screenTexts()
  check(said:find('LEAVE THE GAME NOW', 1, true) and said:find('does not count', 1, true), 'on the whole screen, and it stays: ' .. said)
  check(#w.journal.events == events and not w.said('Track limits'), 'nothing judged')
  check(not w.windows.pace.open, 'no pace window')
end)

case('a race of the championship never says to leave the game', function()
  local w = game({ sessions = { { 'qualifying', 1 }, { 'race', 2 } }, sanctions = {} },
    { sessions = { { type = SessionType.Qualify }, { type = SessionType.Race, laps = 5 } }, cars = { {}, {} }, windows = true })
  local car = w.cars[0]
  w.frame(function() w.sim.isSessionStarted, w.sim.sessionTimeLeft = true, 1000 end)
  w.frame(function() w.sim.sessionTimeLeft, car.lapCount = 0, 3 end)
  w.frame(function() car.lapCount = 4 end)
  w.nextSession(1, w.sessions, { {}, {} })
  w.start()
  check(not w.said('Leave the game') and not screenTexts():find('LEAVE THE GAME', 1, true), 'the race counts')
end)

-- Every window drawn, then a frame to size them.
local function drawAll(w)
  for _, fn in ipairs({ windowRace, windowQualifying, windowStandings, windowPitboard, windowStop, windowPace,
    windowAlert, windowResult, windowStrip }) do window(fn) end
  w.frame()
end

case('at 100 %, the default layout puts no window over another, each as tall as it draws', function()
  local cars, entries = {}, {}
  for k = 1, 12 do
    cars[k] = { name = 'Driver ' .. k, points = 60 - 4 * k, position = k }
    entries[k] = k == 1 and {} or { name = 'Driver ' .. k }
  end
  local context = { cars = cars, pay = { { places = { 10, 6, 4, 3, 2, 1 }, lap_led = 0 } } }
  local w, over, open
  -- The pit board, then the strip: never both.
  for _, choice in ipairs({ { 'never', 'alert pace pitboard race standings stop' }, { 'always', 'alert pace race standings stop strip' } }) do
    w = game({ sessions = { { 'race', 4 } }, context = context,
      sanctions = { mandatory_stop = STOP_1998, pit_lane_speed = true, track_limits = { warnings = 3, seconds = 5 } } },
      { sessions = race, cars = entries, windows = true, stored = { strip = choice[1] } })
    w.start()
    local windows = package.loaded.windows
    windows.tell('Track limits: warning 1 of 3', 'warn')
    windows.tell('Drive-through: box within 3 laps', 'bad')
    windows.tell('Mandatory stop: window open, 1 stop(s)')
    w.frame(function() w.cars[0].lapCount = 3 end)
    w.frame(function() w.cars[0].isInPitlane, w.cars[0].speedKmh = true, 120 end)
    -- Race control as the player opened it.
    w.windows.race.open = true
    drawAll(w)
    drawAll(w)
    over, open = overlaps(w)
    check(open == choice[2], 'the race\'s windows all open: ' .. open)
    check(over == '', 'in a race: ' .. over)
  end

  -- Over the line: the result with what stays.
  for k = 0, 11 do
    w.frame(function() w.cars[k].isInPitlane, w.cars[k].lapCount, w.cars[k].isRaceFinished = false, 10, true end)
  end
  drawAll(w)
  drawAll(w)
  over, open = overlaps(w)
  check(open:find('result', 1, true) ~= nil, 'the result open: ' .. open)
  check(over == '', 'over the line: ' .. over)

  local q = game({ sessions = { { 'qualifying', 2 } }, context = context, sanctions = {} },
    { sessions = { { type = SessionType.Qualify } }, cars = entries, windows = true })
  q.frame()
  drawAll(q)
  drawAll(q)
  over, open = overlaps(q)
  check(over == '', 'in a qualifying (' .. open .. '): ' .. over)
end)
