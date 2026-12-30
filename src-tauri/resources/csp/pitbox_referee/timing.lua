-- The gaps of a race as a timing screen gives them (DISC§6.5), for the race
-- strip and the modern television: the time since the car ahead went past the
-- same point of the lap, which does not swell in a slow corner as a distance
-- over a speed does; and what each gap gained or lost over the last lap.

local lex = require('lexicon')
local M = {}

local app = nil
local POINTS = 100

-- Each car by index: `at`, when it last went past each point; `point`, the
-- last one; at its last passage on the line, the gap to the car ahead (`gap`),
-- which car that was (`to`) and what changed since the passage before (`trend`).
local seen, clock, session = {}, 0, nil

function M.install(a)
  app, seen = a, {}
end

-- The car a place ahead (`step` -1) or behind (1) of `car`; nil without one.
function M.neighbour(car, step)
  for i = 0, app.sim.carsCount - 1 do
    local other = ac.getCar(i)
    if other and other.racePosition == car.racePosition + step then return other end
  end
  return nil
end

-- The whole laps the car a place ahead has on `car`; the first few metres of
-- one not counted, where the lap counter ticks a frame off the spline.
function M.lapsDown(car)
  local other = car.racePosition > 1 and M.neighbour(car, -1)
  if not other then return 0 end
  return math.max(0, math.floor(app.progress(other) - app.progress(car) - 0.002))
end

-- The gap from `car` to the car a place ahead, in milliseconds; from the
-- distance until both went past a same point. Nil for the first, and a lap
-- down: where the two are on the track says nothing then.
function M.interval(car)
  local other = car.racePosition > 1 and M.neighbour(car, -1)
  if not other or M.lapsDown(car) > 0 then return nil end
  local mine, theirs = seen[car.index], seen[other.index]
  local point = mine and mine.point
  local a, b = point and mine.at[point], theirs and point and theirs.at[point]
  -- They passed there after us: the places have just changed.
  if a and b and a >= b then return a - b end
  return app.gapAhead(car)
end

-- `car`'s gap to the car a place ahead, as it is read: « 0.412 », « 1 LAP ».
function M.said(car)
  local laps = M.lapsDown(car)
  if laps > 0 then return lex.laps(laps):upper() end
  local ms = M.interval(car)
  return ms and string.format('%.3f', ms / 1000) or nil
end

-- What `car`'s gap to the car ahead changed by over its last lap, below 0 when
-- it closes in; nil when that is another car than a lap before.
function M.trend(car)
  local s = seen[car.index]
  return s and s.trend
end

-- Each frame.
function M.update()
  local sim = app.sim
  local now = sim.currentSessionTime
  if now < clock or session ~= sim.currentSessionIndex then seen = {} end
  clock, session = now, sim.currentSessionIndex
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car then
      local point = math.floor(car.splinePosition % 1 * POINTS)
      local s = seen[i]
      if not s then
        -- Where it is first seen is not a point it went past.
        s = { at = {}, last = point, lap = car.lapCount }
        seen[i] = s
      elseif point ~= s.last then
        s.at[point], s.point, s.last = now, point, point
      end
    end
  end
  for i = 0, sim.carsCount - 1 do
    local car, s = ac.getCar(i), seen[i]
    if car and s and car.lapCount ~= s.lap then
      local ahead = M.neighbour(car, -1)
      local gap, to = M.interval(car), ahead and ahead.index
      s.trend = gap and s.gap and s.to == to and gap - s.gap or nil
      s.gap, s.to, s.lap = gap, to, car.lapCount
    end
  end
end

return M
