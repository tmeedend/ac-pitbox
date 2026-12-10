-- The one-lap qualifying Pit Box conducts (docs/SPEC-disciplines.md
-- DISC§13.2). Every car waits in the pits. In the job's order (the round's
-- qualifying, fastest first) each is let go, its collisions off, for one
-- flying lap; then it is brought back to the pits and held there. The
-- player's lap comes in its place, alone on the track, and there is no
-- second one. The player is told what to do throughout, and each time is
-- said as it is set.
--
-- What the game records is what Pit Box reads back: a car laps once, so its
-- best lap is that one. Switching the collisions off invalidates the lap it
-- happens in (CSP's lua-sdk): it happens in the pits, on the lap that does
-- not count.

local windows = require('windows')

local M = {}
-- Seconds between two cars sent: over one lap no car of a grid catches the
-- one sent before it.
local SPACING = 10
-- Seconds after its flying lap before a car is brought back: the game has
-- recorded the lap by then.
local SETTLE = 1
-- Seconds a car sent may stand still before its turn is given up, so that
-- the cars after it still run.
local STUCK = 30
-- The same for the player still in their pit: the time to see it is their
-- turn and drive off, from the game's pit menu if need be. Given up after
-- thirty seconds there, the player had not left yet (trial of 2026-12-10).
local PLAYER_PIT = 120

local sim = ac.getSim()
local session = -1
-- Car index -> { phase = 'waiting' | 'out' | 'flying' | 'ending' | 'done',
-- ms, valid }: only the cars that run.
local cars = {}
local order = {}
local sent, lastSent, over = 0, 0, false
-- When the player was last put back in the pits.
local backAt = 0

-- Set by the referee: notes a fact of car `i` in the journal.
M.note = function() end

local function now()
  return sim.currentSessionTime / 1000
end

-- Long enough to outlast any session.
local FOREVER = 1e6
-- Seconds between two times the player is put back in the pits.
local BACK_EVERY = 3

-- An AI waits in its pit until let go, as the game makes an AI wait for its
-- start: parked with `setAINoInput`, it never drove again once let go
-- (trials of 2026-12-10). The player is not held: see `keepInPits`.
local function hold(i, on)
  if i == 0 then
    return
  elseif on then
    physics.setAITimeToStart(i, FOREVER)
  else
    physics.setAITimeToStart(i, 0)
    -- Its out lap, its flying lap, and one more: it is brought back before.
    physics.setAILapsToComplete(i, 3)
  end
end

local function onTrack(c)
  return c.phase ~= 'waiting' and c.phase ~= 'done'
end

-- The cars in the order not done yet, the player left out.
local function left()
  local n = 0
  for i, c in pairs(cars) do
    if i ~= 0 and c.phase ~= 'done' then n = n + 1 end
  end
  return n
end

local function send(i)
  physics.disableCarCollisions(i, true)
  -- Every car drives out of its pit, the player's too: sent to the hotlap
  -- start, an AI stood there and the player's car was put back in the pit
  -- lane (trials of 2026-12-10).
  hold(i, false)
  physics.awakeCar(i)
  local c = cars[i]
  c.phase, c.movedAt = 'out', now()
  M.note(i, 'one_lap_sent')
  if i == 0 then
    windows.tell(string.format('Your turn: leave the pits within %d s, then one flying lap, no second chance',
      PLAYER_PIT))
  end
end

-- The place of a time among the laps set so far.
local function place(ms)
  local p = 1
  for _, c in pairs(cars) do
    if c.valid and c.ms < ms then p = p + 1 end
  end
  return p
end

local function nameOf(i)
  return i == 0 and 'You' or ac.getDriverName(i) or ('Car ' .. i)
end

-- Back to the pits and held there, its time said; then what the player is
-- to do next.
local function bringBack(i, c, ms, valid, why)
  c.phase, c.ms, c.valid = 'done', ms, valid
  physics.teleportCarTo(i, ac.SpawnSet.Pits)
  hold(i, true)
  -- Back in its pit an AI is driving, not waiting for a start: parked too.
  if i ~= 0 then physics.setAINoInput(i, true) end
  windows.tell(valid and string.format('%s  %s  P%d', nameOf(i), windows.lapTime(ms), place(ms))
    or (nameOf(i) .. '  no time: ' .. why))
  local n = left()
  if i == 0 and n > 0 then
    windows.tell(string.format('Stay until every car has run (%d to go): the grid is made at the end', n))
  end
end

-- The player drives freely, and is put back in the pits when on the track
-- out of turn. Their controls locked — `setCarNoInput`, then
-- `lockUserControlsFor` once or renewed each frame — the player could not
-- drive off when let go, autopilot included (trials of 2026-12-10); a
-- teleport to the pits never failed.
local function keepInPits()
  local c = cars[0]
  if c and onTrack(c) then return end
  local car = ac.getCar(0)
  if not car or car.isInPitlane or car.isInPit or now() - backAt < BACK_EVERY then return end
  backAt = now()
  physics.teleportCarTo(0, ac.SpawnSet.Pits)
  windows.tell(c and c.phase == 'done' and 'Back to the pits: your turn is over'
    or 'Back to the pits: wait for your turn')
end

-- The line is where the position along the lap wraps: the first time on the
-- track starts the flying lap, the second ends it. In the pit lane the line
-- starts nothing.
local function follow(i, c, car)
  local at = car.splinePosition
  local crossed = not car.isInPitlane and c.spline ~= nil and c.spline > 0.5 and at < 0.5
  c.spline = at
  if (car.speedKmh or 0) > 5 then c.movedAt = now() end
  if c.phase == 'out' and crossed then
    c.phase = 'flying'
  elseif c.phase == 'flying' and crossed then
    c.phase, c.endAt = 'ending', now()
  elseif c.phase == 'ending' and now() - c.endAt >= SETTLE then
    local ms = car.previousLapTimeMs or 0
    M.note(i, 'one_lap_done')
    bringBack(i, c, ms, ms > 0 and car.isLastLapValid ~= false, 'lap invalid')
  elseif now() - c.movedAt >= (i == 0 and car.isInPit and PLAYER_PIT or STUCK) then
    M.note(i, 'one_lap_stuck')
    bringBack(i, c, 0, false, 'never got going')
  end
end

-- Each frame: `kind`, the session's kind in the job; `list`, the job's
-- order. Holds every car when a one-lap session starts, then sends them.
function M.update(kind, list)
  if sim.currentSessionIndex ~= session then
    session, cars, order, sent, lastSent, over = sim.currentSessionIndex, {}, {}, 0, now(), false
    backAt = -BACK_EVERY
    if kind == 'one_lap_qualifying' and list and #list > 0 then
      order = list
      for i = 0, sim.carsCount - 1 do hold(i, true) end
      for _, i in ipairs(order) do cars[i] = { phase = 'waiting' } end
      local before = 0
      for _, i in ipairs(order) do
        if i == 0 then break end
        before = before + 1
      end
      windows.tell(cars[0]
        and string.format('One-lap qualifying, one flying lap each. Wait in the pits: %d car%s before you',
          before, before == 1 and '' or 's')
        or string.format('One-lap qualifying: only the top %d of the qualifying run it', #order))
    end
  end
  -- To the end, the grid set: another lap would move it.
  if #order > 0 then keepInPits() end
  if #order == 0 or over then return end
  for i, c in pairs(cars) do
    local car = ac.getCar(i)
    if car and onTrack(c) then follow(i, c, car) end
  end
  local i = order[sent + 1]
  if not i then
    if left() == 0 and not (cars[0] and onTrack(cars[0])) then
      over = true
      windows.tell('Every car has run: the grid is set, you can leave the session')
    end
    return
  end
  if now() - lastSent < SPACING then return end
  -- The player alone on the track: sent once everyone else is back, and
  -- nobody sent until the player is.
  local busy = false
  for _, c in pairs(cars) do busy = busy or onTrack(c) end
  if (cars[0] and onTrack(cars[0])) or (i == 0 and busy) then return end
  send(i)
  sent, lastSent = sent + 1, now()
end

-- The session as the qualifying window shows it: nil outside a one-lap
-- session Pit Box conducts. `mine`: the player's part (nil when the player
-- does not run), `first`: how many cars go before the player, `left`: the
-- other cars still to run, `pole`: the best time so far, `over`.
function M.status()
  if #order == 0 then return nil end
  local first, pole = 0, nil
  for k = sent + 1, #order do
    if order[k] == 0 then break end
    first = first + 1
  end
  for _, c in pairs(cars) do
    if c.valid and (not pole or c.ms < pole) then pole = c.ms end
  end
  local c = cars[0]
  return {
    mine = c and { phase = c.phase, ms = c.ms, valid = c.valid },
    first = c and c.phase == 'waiting' and first or 0,
    left = left(),
    pole = pole,
    over = over,
  }
end

return M
