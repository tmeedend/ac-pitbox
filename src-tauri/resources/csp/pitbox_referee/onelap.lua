-- The one-lap qualifying Pit Box conducts (docs/SPEC-disciplines.md
-- DISC§13.2). Every car waits in the pits. In the job's order (the round's
-- qualifying, fastest first) each is sent to the hotlap start, just before
-- the line, its collisions off, for one flying lap; then it is brought back
-- to the pits and held there. The player's lap comes in its place, alone on
-- the track, and there is no second one. Each time is said as it is set.
--
-- What the game records is what Pit Box reads back: a car laps once, so its
-- best lap is that one. The teleport and the collisions switched off
-- invalidate the lap they happen in (CSP's lua-sdk): both happen before the
-- line, on the lap that does not count.

local windows = require('windows')

local M = {}
-- Seconds between two cars sent: the spawn point is clear again, and over
-- one lap no car of a grid catches the one sent before it.
local SPACING = 10
-- Seconds after its flying lap before a car is brought back: the game has
-- recorded the lap by then.
local SETTLE = 1

local sim = ac.getSim()
local session = -1
-- Car index -> { phase = 'waiting' | 'out' | 'flying' | 'ending' | 'done',
-- ms, valid }: only the cars that run.
local cars = {}
local order = {}
local sent, lastSent = 0, 0

local function now()
  return sim.currentSessionTime / 1000
end

local function hold(i, on)
  if i == 0 then physics.setCarNoInput(on) else physics.setAINoInput(i, on) end
end

local function onTrack(c)
  return c.phase ~= 'waiting' and c.phase ~= 'done'
end

local function send(i)
  physics.disableCarCollisions(i, true)
  physics.teleportCarTo(i, ac.SpawnSet.HotlapStart)
  hold(i, false)
  physics.awakeCar(i)
  cars[i].phase = 'out'
  if i == 0 then windows.tell('Your lap: one flying lap from the line, no second chance') end
end

-- The place of a time among the laps set so far.
local function place(ms)
  local p = 1
  for _, c in pairs(cars) do
    if c.valid and c.ms < ms then p = p + 1 end
  end
  return p
end

local function bringBack(i, c, car)
  local ms = car.previousLapTimeMs or 0
  c.phase, c.ms, c.valid = 'done', ms, ms > 0 and car.isLastLapValid ~= false
  physics.teleportCarTo(i, ac.SpawnSet.Pits)
  hold(i, true)
  local name = i == 0 and 'You' or ac.getDriverName(i) or ('Car ' .. i)
  windows.tell(c.valid and string.format('%s  %s  P%d', name, windows.lapTime(ms), place(ms))
    or (name .. '  no time: lap invalid'))
end

-- The line is where the position along the lap wraps: from the hotlap
-- start, the first time starts the flying lap, the second ends it.
local function follow(i, c, car)
  local at = car.splinePosition
  local crossed = c.spline ~= nil and c.spline > 0.5 and at < 0.5
  c.spline = at
  if c.phase == 'out' and crossed then
    c.phase = 'flying'
  elseif c.phase == 'flying' and crossed then
    c.phase, c.endAt = 'ending', now()
  elseif c.phase == 'ending' and now() - c.endAt >= SETTLE then
    bringBack(i, c, car)
  end
end

-- Each frame: `kind`, the session's kind in the job; `list`, the job's
-- order. Holds every car when a one-lap session starts, then sends them.
function M.update(kind, list)
  if sim.currentSessionIndex ~= session then
    session, cars, order, sent, lastSent = sim.currentSessionIndex, {}, {}, 0, now()
    if kind == 'one_lap_qualifying' and list and #list > 0 then
      order = list
      for i = 0, sim.carsCount - 1 do hold(i, true) end
      for _, i in ipairs(order) do cars[i] = { phase = 'waiting' } end
    end
  end
  if #order == 0 then return end
  for i, c in pairs(cars) do
    local car = ac.getCar(i)
    if car and onTrack(c) then follow(i, c, car) end
  end
  local i = order[sent + 1]
  if not i or now() - lastSent < SPACING then return end
  -- The player alone on the track: sent once everyone else is back, and
  -- nobody sent until the player is.
  local busy = false
  for _, c in pairs(cars) do busy = busy or onTrack(c) end
  if (cars[0] and onTrack(cars[0])) or (i == 0 and busy) then return end
  send(i)
  sent, lastSent = sent + 1, now()
end

-- The player's part, for the qualifying window: nil when the player does
-- not run; else the phase, the time once done, and how many cars go first.
function M.mine()
  local c = cars[0]
  if not c then return nil end
  local first = 0
  for k = sent + 1, #order do
    if order[k] == 0 then break end
    first = first + 1
  end
  return { phase = c.phase, ms = c.ms, valid = c.valid, first = c.phase == 'waiting' and first or 0 }
end

return M
