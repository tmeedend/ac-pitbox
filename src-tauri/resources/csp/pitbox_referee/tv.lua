-- The period TV moments (docs/SPEC-disciplines.md DISC§6.5): when the
-- player chose "Period TV" and the season's era has a broadcast of its own
-- (`theme.lua`, `broadcast`), pieces in that broadcast's codes over the
-- picture, drawn on the whole screen (the manifest's `[UI_CALLBACKS]`).
-- They show only while the player watches — a replay or track camera,
-- another car followed —, never while driving from the car.
--
-- The recent seasons' pieces are `tvmodern.lua`'s, but for the penalty card.
-- Pieces of our own: never a logo, a brand or the copy of a real one.
-- Sizes are the mockups' (docs/essais-championnats/ux, TV1994Duel,
-- TV1994Results, TV8493) on a screen 1080 high, brought to the player's.

local P = require('paint')
local modern = require('tvmodern')
local rect, text, width, textRight = P.rect, P.text, P.width, P.textRight

local M = {}

local app = nil
local B, C = nil, nil

-- How long each piece shows.
local DUEL_MS = 6000
local ORDER_MS = 8000
local FASTEST_MS = 6000
local CAPTION_MS = 5000
-- A duel at the line: the two cars closer than this.
local DUEL_GAP_MS = 2000
local ORDER_ROWS = 6

-- What the race has been, read each frame: each car's laps and the sum of
-- its lap times (a finished car's race time), the cars over the line
-- (`done`) and the order they crossed it in (`order`).
local race = nil
local function reset(session)
  race = { session = session, laps = {}, total = {}, done = {}, doneAt = {}, order = {}, fastest = nil, leaderLap = nil,
    focused = nil, watched = false }
  -- The pieces on screen, by slot, each `{ kind, t, ms, ... }`: `main` the
  -- duel or the running order — never both —, `right` the fastest lap,
  -- `bottom` the filmed driver's caption.
  M.slots = {}
  M.waiting = nil
end

local function now() return app.sim.currentSessionTime end

local function isRace()
  local kind = app.kind()
  return kind == 'race' or kind == 'sprint_race'
end

-- The player watches: a replay, a track or start camera, another car
-- followed. The track camera counts even while the player drives (F3): no
-- exception, a choice (DISC§6.5).
local WATCHING = { [3] = true, [4] = true, [9] = true }
local function watching()
  local sim = app.sim
  if sim.isReplayActive then return true end
  if WATCHING[sim.cameraMode or 0] then return true end
  return (sim.focusedCar or 0) > 0
end

-- A TV moment: the period's TV chosen, a season whose era has one, the
-- player watching — in any session. The driver's windows step aside then
-- (`windows.lua`).
function M.moment()
  return B ~= nil and app ~= nil and app.job ~= nil and watching()
end

local function focused()
  local f = app.sim.focusedCar or 0
  return f >= 0 and f or 0
end

-- A car by its place on the road.
local function atPlace(place)
  for i = 0, app.sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.racePosition == place then return car end
  end
  return nil
end

-- A driver as TV wrote them: the surname in capitals, the player "YOU".
local function nameOf(i)
  if i == 0 then return 'YOU' end
  local game = ac.getDriverName and ac.getDriverName(i)
  local c = app.job.context.cars[i + 1]
  local name = (game and game ~= '' and game) or (c and c.name) or ('CAR ' .. i)
  local surname = name:match('(%S+)%s*$') or name
  -- A name that ends in a number ("AI 5") is no surname.
  return (surname:match('^%d+$') and name or surname):upper()
end

local function numberOf(i)
  local n = ac.getDriverNumber and ac.getDriverNumber(i)
  return tostring(n and n > 0 and n or i)
end

local function nationOf(i)
  local n = ac.getDriverNationCode and ac.getDriverNationCode(i)
  return n and n ~= '' and n or '—'
end

M.nameOf = nameOf

local function gap(ms) return string.format('%.3f', ms / 1000) end

local function lapTime(ms)
  if not ms or ms <= 0 then return '' end
  local s = ms / 1000
  return string.format('%d:%06.3f', math.floor(s / 60), s % 60)
end

M.lapTime = lapTime

-- A race time or a gap as the results sheet writes them: 1:18'40.885,
-- 1'08.229, 16.664.
local function raceTime(ms)
  local s = ms / 1000
  local h, m = math.floor(s / 3600), math.floor(s % 3600 / 60)
  if h > 0 then return string.format("%d:%02d'%06.3f", h, m, s % 60) end
  if m > 0 then return string.format("%d'%06.3f", m, s % 60) end
  return string.format('%.3f', s)
end

local function show(slot, piece)
  piece.t = now()
  M.slots[slot] = piece
end

local function on(slot)
  local p = M.slots[slot]
  if p and now() - p.t >= 0 and now() - p.t < p.ms then return p end
  M.slots[slot] = nil
  return nil
end

-- The running order at the start of a lap; after the duel when one shows.
local function order()
  local piece = { kind = 'order', ms = ORDER_MS }
  if on('main') and on('main').kind == 'duel' then M.waiting = piece else show('main', piece) end
end

-- The car followed crossed the line: a duel when the car ahead or behind
-- is within `DUEL_GAP_MS` (only with live gaps, from 1994).
local function crossed(car)
  if not B.tiles or B.modern then return end
  local ahead, behind = app.gapAhead(car), app.gapBehind(car)
  local front, back, ms
  if ahead and ahead < DUEL_GAP_MS and (not behind or ahead <= behind) then
    front, back, ms = atPlace(car.racePosition - 1), car, ahead
  elseif behind and behind < DUEL_GAP_MS then
    front, back, ms = car, atPlace(car.racePosition + 1), behind
  end
  if not (front and back) then return end
  local was = on('main')
  if was and was.kind == 'order' then M.waiting = was end
  show('main', { kind = 'duel', ms = DUEL_MS, front = front.index, back = back.index, gap = ms })
end

-- Each frame, whatever the look: the race kept up to date, the pieces
-- started at their moment.
function M.update(t)
  B = t.broadcast
  if not (app and app.job) then return end
  local sim = app.sim
  if not race or race.session ~= sim.currentSessionIndex then reset(sim.currentSessionIndex) end
  if not isRace() then return end
  local f = focused()
  local leader = atPlace(1)
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    local seen = race.laps[i]
    if car and seen and car.lapCount < seen then
      -- The session started again.
      reset(sim.currentSessionIndex)
      return
    end
    if car and seen and car.lapCount > seen and not race.done[i] then
      race.total[i] = (race.total[i] or 0) + math.max(car.previousLapTimeMs or 0, 0)
      -- The green of a rolling start: the first over the line after it.
      if car.lapCount == app.formation() then race.green = math.min(race.green or math.huge, race.total[i]) end
      if B and i == f and car.lapCount >= 1 and not car.isRaceFinished then crossed(car) end
    end
    if car then
      race.laps[i] = car.lapCount
      if car.isRaceFinished and not race.done[i] then
        race.done[i] = true
        race.doneAt[i] = sim.currentSessionTime
        race.order[#race.order + 1] = i
      end
      local best = car.bestLapTimeMs or 0
      if best > 0 and (not race.fastest or best < race.fastest.ms) then
        race.fastest = { ms = best, i = i }
        if B and (B.modern or not B.tiles) then
          show('right', { kind = 'fastest', ms = FASTEST_MS, i = i, lap = best, n = car.lapCount - app.formation() })
        end
      end
    end
  end
  if leader and leader.lapCount ~= race.leaderLap then
    if B and not B.modern and race.leaderLap and leader.lapCount >= 1 and not leader.isRaceFinished then order() end
    race.leaderLap = leader.lapCount
  end
  if M.waiting and not on('main') then
    show('main', M.waiting)
    M.waiting = nil
  end
  -- The filmed driver named when the camera comes to them (before 1994).
  local w = watching()
  if B and not B.tiles and w and (f ~= race.focused or not race.watched) then
    show('bottom', { kind = 'caption', ms = CAPTION_MS, i = f })
  end
  race.focused, race.watched = f, w
end

-- The lap the leader is on, out of the race's when it is in laps.
local function lapLine(withTotal)
  local leader = atPlace(1)
  if not leader then return nil end
  local lap, laps = app.racing(leader)
  if withTotal and laps then return string.format('LAP %d / %d', lap, laps) end
  return 'LAP ' .. (leader.lapCount + 1 - app.formation())
end

-- The duel at the line (from 1994): two numbered tiles at the edges, the
-- names on bands, the gap in the middle.
local function drawDuel(p, W)
  local y = 860
  local function side(i, place, left)
    local tx = left and 150 or W - 260
    rect(tx, y, tx + 110, y + 140, C.tile)
    local digit = tostring(place)
    text(digit, 108, tx + (110 - width(digit, 108, B.fonts.name)) / 2, y + (140 - 108 * 1.2) / 2, C.onTile, B.fonts.name)
    local bx = left and 274 or W - 534
    rect(bx, y + 24, bx + 260, y + 40, C.tile)
    local name, number = nameOf(i), numberOf(i)
    local nw, mw = width(name, 46, B.fonts.name), width(number, 40, B.fonts.name)
    local bw = 18 + nw + 18 + mw + 18
    local x1 = left and 274 or W - 274 - bw
    rect(x1, y + 70, x1 + bw, y + 70 + 12 + 46 * 1.2, C.band)
    text(name, 46, x1 + 18, y + 76, C.name, B.fonts.name)
    text(number, 40, x1 + 36 + nw, y + 76 + 46 * 1.2 - 40 * 1.2, C.number, B.fonts.name)
  end
  local front, back = ac.getCar(p.front), ac.getCar(p.back)
  side(p.front, front and front.racePosition or 1, true)
  side(p.back, back and back.racePosition or 2, false)
  local g = gap(p.gap)
  local gw = width(g, 54, B.fonts.name)
  text(g, 54, (W - gw) / 2 + 2, y + 20, rgbm(0, 0, 0, 1), B.fonts.name)
  text(g, 54, (W - gw) / 2, y + 18, C.figure, B.fonts.name)
end

-- The first six on the road, two columns of three: with the leader's last
-- lap and each one's gap to the leader from 1994, names only before.
local function drawOrder()
  local cars = {}
  for k = 1, ORDER_ROWS do
    local car = atPlace(k)
    if car then cars[#cars + 1] = car end
  end
  if B.tiles then
    local tag = lapLine(true)
    if tag then
      local tw = P.run(tag, 28, 0, 0, nil, B.fonts.name, 0.08)
      rect(150, 72, 150 + 28 + tw, 72 + 8 + 28 * 1.2, C.tile)
      P.run(tag, 28, 164, 76, C.onTile, B.fonts.name, 0.08)
    end
    local x0, y0, colW, rowH = 150 + 22, 120 + 16, 548, 36 * 1.2
    rect(150, 120, 150 + 1180, 120 + 32 + 3 * rowH + 2 * 8, C.order)
    local behind = 0
    for k, car in ipairs(cars) do
      if k > 1 then behind = behind + (app.gapAhead(car) or 0) end
      local col, row = math.floor((k - 1) / 3), (k - 1) % 3
      local x, y = x0 + col * (colW + 40), y0 + row * (rowH + 8)
      rect(x, y, x + 44, y + rowH, C.tile)
      local pos = tostring(k)
      text(pos, 36, x + (44 - width(pos, 36, B.fonts.name)) / 2, y, C.onTile, B.fonts.name)
      text(nameOf(car.index), 36, x + 58, y, C.name, B.fonts.name)
      local fig = k == 1 and lapTime(car.previousLapTimeMs) or gap(behind)
      textRight(fig, 36, x + colW, y, C.figure, B.fonts.name)
    end
  else
    local tag = lapLine(false)
    if tag then
      local tw = P.run(tag, 40, 0, 0, nil, B.fonts.name, 0.08)
      rect(150, 80, 150 + 36 + tw, 80 + 12 + 40 * 1.2, C.band)
      P.run(tag, 40, 168, 86, C.name, B.fonts.name, 0.08)
    end
    local wide = 0
    for _, car in ipairs(cars) do wide = math.max(wide, width(nameOf(car.index), 34, B.fonts.name)) end
    local rowH = 34 * 1.2
    rect(150, 150, 150 + 22 + 28 + 18 + wide + 22, 150 + 28 + #cars * rowH + (#cars - 1) * 4, C.order)
    for k, car in ipairs(cars) do
      local y = 150 + 14 + (k - 1) * (rowH + 4)
      textRight(tostring(k), 34, 150 + 22 + 28, y, C.place, B.fonts.name)
      text(nameOf(car.index), 34, 150 + 22 + 28 + 18, y, C.name, B.fonts.name)
    end
  end
end

-- The fastest lap (before 1994, the only timing shown live).
local function drawFastest(p, W)
  local line = nameOf(p.i) .. '  ' .. lapTime(p.lap)
  local w = math.max(width(line, 40, B.fonts.name), width('FASTEST LAP', 24, B.fonts.soft))
  rect(W - 150 - 40 - w, 80, W - 150, 80 + 16 + 24 * 1.2 + 40 * 1.2, C.band)
  textRight('FASTEST LAP', 24, W - 170, 88, C.soft, B.fonts.soft)
  textRight(line, 40, W - 170, 88 + 24 * 1.2, C.name, B.fonts.name)
end

-- The filmed driver (before 1994): the place in a white square, the name
-- and the car's number.
local function drawCaption(p)
  local car = ac.getCar(p.i)
  if not car then return end
  local pos = tostring(car.racePosition)
  local h = 8 + 58 * 1.1
  local pw = 40 + width(pos, 58, B.fonts.name)
  rect(150, 900, 150 + pw, 900 + h, C.tile)
  text(pos, 58, 170, 900 + (h - 58 * 1.2) / 2, C.onTile, B.fonts.name)
  local name, sub = nameOf(p.i), 'CAR ' .. numberOf(p.i)
  local w = 52 + math.max(width(name, 46, B.fonts.name), width(sub, 24, B.fonts.soft))
  rect(150 + pw, 900, 150 + pw + w, 900 + h, C.band)
  text(name, 46, 150 + pw + 26, 902, C.name, B.fonts.name)
  text(sub, 24, 150 + pw + 26, 902 + 46 * 1.05, C.soft, B.fonts.soft)
end

-- How long the player's penalty card shows over the line before the
-- corrected sheet (DISC§6.6), in milliseconds.
local CARD_MS = 4000

-- A penalty as the card shows it: '+1 MIN', '+20 S', 'DISQUALIFIED',
-- 'NOT SCORED', '-2 LAPS'.
local function cardOf(own)
  local seconds, lost = own.s, own.lost
  if own.dq then return own.notScored and 'NOT SCORED' or 'DISQUALIFIED' end
  if lost > 0 then
    return string.format('-%d LAP%s', lost, lost == 1 and '' or 'S') .. (seconds > 0 and string.format(' +%d S', seconds) or '')
  end
  if seconds % 60 == 0 then return string.format('+%d MIN', seconds / 60) end
  return string.format('+%d S', seconds)
end

-- The cars over the line in the order Pit Box will classify them
-- (DISC§6.6): the game's, a car with laps lost unscored dropped behind those
-- with more laps left, one with time added dropped behind the cars of
-- its lap that crossed less than that after it, a disqualified one last.
-- `pen[i]`: `{ s = seconds, dq, notScored, lost = laps }`.
local function corrected(over, pen)
  local laps = function(i) return ac.getCar(i).lapCount - pen[i].lost end
  local moved = function(i) return pen[i].s > 0 or pen[i].lost > 0 end
  local at = function(i) return (race.doneAt[i] or 0) + pen[i].s * 1000 end
  local out = {}
  for _, i in ipairs(over) do
    if not moved(i) and not pen[i].dq then out[#out + 1] = i end
  end
  for _, i in ipairs(over) do
    if moved(i) and not pen[i].dq then
      local k = #out + 1
      for n, j in ipairs(out) do
        if laps(j) < laps(i) or laps(j) == laps(i) and at(j) > at(i) then
          k = n
          break
        end
      end
      table.insert(out, k, i)
    end
  end
  for _, i in ipairs(over) do
    if pen[i].dq then out[#out + 1] = i end
  end
  return out, at, laps
end

-- The final result, once the player is over the line (nil before, and out
-- of a race): the first six over it in the game's order, and the player's
-- line when further back, with the car just ahead of them — a penalty that
-- drops the player behind a car would otherwise leave a hole in the places
-- (seen on the bench) —; not the order they crossed it in, which a car
-- the game finishes on time upsets (seen on the bench). Each row `{ i,
-- place, ms }` — the winner's race time — or `{ i, place, gap }` — to the
-- winner — or `{ i, place, down }` — laps behind —; then the laps, what
-- Pit Box adds to the player's race (`verdict`) and the points the place
-- pays in the season's scale. Read by the TV sheet and the cockpit window.
-- A player disqualified who drove on is not who ends the race: the sheet
-- waits for the first car classified over the line, whoever the game
-- flagged first (seen on the bench: « DQ You » alone).
function M.result()
  if not (app and app.job and race and isRace()) then return nil end
  local out = app.out()
  if not (race.done[0] or out) then return nil end
  local over = {}
  for _, i in ipairs(race.order) do over[#over + 1] = i end
  -- Out at the black flag before the line: on the sheet all the same, last.
  if not race.done[0] then over[#over + 1] = 0 end
  table.sort(over, function(a, b) return ac.getCar(a).racePosition < ac.getCar(b).racePosition end)
  local pen = {}
  for _, i in ipairs(over) do
    local o = app.owed(i)
    pen[i] = { s = o and o.seconds or 0, dq = o ~= nil and o.dq, notScored = o ~= nil and o.notScored,
      lost = o and o.lapsLost or 0 }
  end
  local order, at, laps = corrected(over, pen)
  local winner = order[1]
  -- The disqualified last in the order: none classified over the line yet,
  -- the sheet waits while one still runs; so with the first, or the player,
  -- laps down: those still running end ahead (seen on the bench, P2 then P8).
  if not winner then return nil end
  if pen[winner].dq or pen[winner].lost > 0 or pen[0].lost > 0 and not pen[0].dq then
    for i = 0, app.sim.carsCount - 1 do
      local o = not race.done[i] and app.owed(i)
      if o and not o.dq and not app.retired(i) then return nil end
    end
  end
  local rows, mine = {}, nil
  for n, i in ipairs(order) do
    if i == 0 then mine = n end
  end
  for n, i in ipairs(order) do
    if n <= ORDER_ROWS or mine and n >= mine - 1 and n <= mine then
      local row = { i = i, place = n }
      if pen[i].dq then
        row.place, row.dq = pen[i].notScored and 'NS' or 'DQ', true
      elseif i == winner then
        -- From the green, as Pit Box counts it (DISC§6.3).
        row.ms = (race.total[i] or 0) - (race.green or 0) + pen[i].s * 1000
      elseif laps(i) < laps(winner) then
        row.down = laps(winner) - laps(i)
      else
        -- Between the two crossings of the line, as the TV timed it: summed
        -- lap times do not give it, the first lap of each car counting from
        -- its own place on the grid (seen on the bench: P3 to P5 at +0.000).
        row.gap = math.max(at(i) - at(winner), 0)
      end
      rows[#rows + 1] = row
    end
  end
  local own = pen[0]
  local verdict
  if own.dq then
    verdict = own.notScored and 'Your race: not scored' or 'Your race: disqualified'
  elseif own.s > 0 or own.lost > 0 then
    local what = {}
    if own.lost > 0 then what[1] = string.format('%d lap%s lost', own.lost, own.lost == 1 and '' or 's') end
    if own.s > 0 then what[#what + 1] = string.format('+%d s added', own.s) end
    verdict = string.format('Your race: %s, P%d', table.concat(what, ', '), mine)
  else
    verdict = 'Your race: no penalty'
  end
  race.sheetAt = race.sheetAt or app.sim.currentSessionTime
  local pay = app.pay()
  local card = (own.dq or own.s > 0 or own.lost > 0) and app.sim.currentSessionTime - race.sheetAt < CARD_MS
  return {
    rows = rows,
    -- The formation lap of a rolling start is no racing lap.
    laps = math.max(laps(winner) - app.formation(), 0),
    verdict = verdict,
    points = not own.dq and pay and pay.places[mine] or 0,
    -- The player's penalty, shown alone first, then the corrected sheet.
    card = card and cardOf(own) or nil,
  }
end

-- A row's figure as the sheet writes it.
function M.figureOf(row)
  if row.dq then return '' end
  if row.ms then return raceTime(row.ms) end
  if row.down then return row.down .. (row.down == 1 and ' LAP' or ' LAPS') end
  return raceTime(row.gap)
end

-- The player's penalty over the line, alone, before the corrected sheet
-- (DISC§6.6): the band's tile "YOU" and the penalty, large.
local function drawCard(W, card)
  local size, h = 96, 24 + 96 * 1.2
  local tile = 60 + width('YOU', 48, B.fonts.name)
  local bw = 80 + width(card, size, B.fonts.name)
  local x, y = (W - tile - bw) / 2, 440
  rect(x, y, x + tile, y + h, C.tile)
  text('YOU', 48, x + 30, y + (h - 48 * 1.2) / 2, C.onTile, B.fonts.name)
  rect(x + tile, y, x + tile + bw, y + h, C.band)
  text(card, size, x + tile + 40, y + 12, C.figure, B.fonts.name)
end

-- The final result as the period's TV showed it.
local function drawResult(W, r)
  if B.modern then return modern.result(B, W, r, { name = nameOf, figure = M.figureOf }) end
  local rows = r.rows
  local x0, x1 = (W - 1260) / 2, (W + 1260) / 2
  local rowH = 44 * 1.2
  local H = 26 + 52 * 1.2 + 16 + 3 + 18 + #rows * (rowH + 6) + 22 + 14 + 30 * 1.2 + 34
  rect(x0, 150, x1, 150 + H, C.sheet)
  local y = 150 + 26
  P.run('FINAL RESULT', 52, x0 + 40, y, C.name, B.fonts.name, 0.06)
  local where = (ac.getTrackName and ac.getTrackName() or ''):upper()
  local right = (where ~= '' and (where .. ' · ') or '') .. r.laps .. ' LAPS'
  textRight(right, 32, x1 - 40, y + (52 - 32) * 1.2 - 4, C.soft, B.fonts.name)
  y = y + 52 * 1.2 + 16
  rect(x0 + 40, y, x1 - 40, y + 3, C.rule)
  y = y + 3 + 18
  for _, row in ipairs(rows) do
    local i = row.i
    local x = x0 + 40
    local pos = tostring(row.place)
    if B.tiles then
      rect(x, y, x + 56, y + rowH, C.tile)
      text(pos, 44, x + (56 - width(pos, 44, B.fonts.name)) / 2, y, C.onTile, B.fonts.name)
    else
      textRight(pos, 44, x + 56, y, C.place, B.fonts.name)
    end
    textRight(numberOf(i), 44, x + 56 + 18 + 70, y, C.number, B.fonts.name)
    text(nameOf(i), 44, x + 56 + 18 + 70 + 18, y, C.name, B.fonts.name)
    text(nationOf(i), 44, x1 - 40 - 270 - 18 - 110, y, C.soft, B.fonts.name)
    textRight(M.figureOf(row), 44, x1 - 40, y, C.figure, B.fonts.name)
    y = y + rowH + 6
  end
  y = y + 22 - 6
  rect(x0 + 40, y, x1 - 40, y + 2, C.ruleSoft)
  y = y + 14
  text(r.verdict, 30, x0 + 40, y, C.soft, B.fonts.soft)
  textRight(string.format('+%g PTS', r.points), 30, x1 - 40, y, C.figure, B.fonts.name)
end

-- What cannot wait, said in the broadcast's band while the driver's windows
-- are away (`windows.lua` sets it): `{ text, you, t, ms }`, `you` when it
-- is the player's own (a tile "YOU" before it); and `M.boxNow`, the last
-- lap to start the mandatory stop, held as long as it lasts.
M.band, M.boxNow = nil, false
local BAND_Y = 760
local function drawBand(W)
  local b = M.band
  local live = b and now() - b.t >= 0 and now() - b.t < b.ms
  local said, you
  if live then
    said, you = b.text, b.you
  elseif M.boxNow then
    said, you = 'BOX THIS LAP', true
  else
    return
  end
  if B.modern then return modern.band(B, C, W, said, you) end
  local size, h = 40, 12 + 40 * 1.2
  local tile = you and (36 + width('YOU', size, B.fonts.name)) or 0
  local bw = 44 + width(said, size, B.fonts.name)
  local x = (W - tile - bw) / 2
  if you then
    rect(x, BAND_Y, x + tile, BAND_Y + h, C.tile)
    text('YOU', size, x + 18, BAND_Y + 6, C.onTile, B.fonts.name)
  end
  rect(x + tile, BAND_Y, x + tile + bw, BAND_Y + h, C.band)
  text(said, size, x + tile + 22, BAND_Y + 6, you and C.name or C.figure, B.fonts.name)
end

-- The whole screen, each frame: what is on while the player watches.
function M.draw()
  if not (app and app.job and B and race) or not watching() then return end
  P.alpha = 1
  -- Out of a race, only what cannot wait.
  if not isRace() then
    C = B.colors
    P.K = (app.sim.windowHeight or 1080) / 1080
    drawBand((app.sim.windowWidth or 1920) / P.K)
    return
  end
  C = B.colors
  local sim = app.sim
  -- On a screen 1080 high; a wider one has more room at the sides.
  P.K = (sim.windowHeight or 1080) / 1080
  local W = (sim.windowWidth or 1920) / P.K
  local r = M.result()
  if r then
    if r.card then drawCard(W, r.card) else drawResult(W, r) end
    return
  end
  drawBand(W)
  if B.modern then
    return modern.draw(B, W, { name = nameOf, lapTime = lapTime, focused = focused(), fastest = on('right') })
  end
  local main = on('main')
  if main and main.kind == 'duel' then drawDuel(main, W) end
  if main and main.kind == 'order' then drawOrder() end
  local right = on('right')
  if right then drawFastest(right, W) end
  local bottom = on('bottom')
  if bottom then drawCaption(bottom) end
end

function M.install(a)
  app = a
  race = nil
  modern.install(a)
end

return M
