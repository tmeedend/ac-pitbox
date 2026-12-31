-- The tyre sets of a car, as CSP names them: which are dry, which to fit next;
-- and the stop of an AI held to two dry compounds (DISC§6), which AC's AI does
-- not make of itself.
--
-- The referee's script (`pitbox_referee.lua`) runs `watch` once a frame, AI by
-- AI, and gives it what it needs (`M.install`).

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, compoundsOwed, sinceStart, formationLaps, pitRoad

-- More tyre sets than any car has: what CSP answers past the last one is not
-- documented.
local MOST = 16

-- The tyre sets of car `i`: `{ index, short, long }`, up to the first one CSP
-- does not name, or names again.
function M.of(i)
  local list, seen = {}, {}
  for k = 0, MOST - 1 do
    local short, long = ac.getTyresName(i, k), ac.getTyresLongName(i, k)
    local key = (short or '') .. '|' .. (long or '')
    if key == '|' or seen[key] then break end
    seen[key] = true
    list[#list + 1] = { index = k, short = short or '', long = long or '' }
  end
  return list
end

local WET_SHORT = { w = true, wet = true, i = true, int = true, inter = true }
local function isDry(tyre)
  local long = tyre.long:lower()
  return not (WET_SHORT[tyre.short:lower()] or long:find('wet') or long:find('rain') or long:find('inter'))
end

-- The dry set after the one fitted, back to the first past the last; nil when
-- the car has no other.
function M.nextDry(i)
  local fitted = ac.getCar(i).compoundIndex
  local first, after
  for _, tyre in ipairs(M.of(i)) do
    if tyre.index ~= fitted and isDry(tyre) then
      first = first or tyre.index
      if tyre.index > fitted then after = after or tyre.index end
    end
  end
  return after or first
end

-- Where in the race an AI comes in: spread from 30 to 70 % of it, two cars in
-- a row far apart, as a team's two would share one box.
local FROM, SPREAD, GOLDEN = 0.3, 0.4, 0.618
local function shareOf(i) return FROM + SPREAD * (i * GOLDEN % 1) end

-- Whether car `i` is to be called in: its share of the race run, and at least
-- one lap left after the stop — called, an AI comes in at the end of its lap
-- (seen in the game).
local function isTime(i, car)
  local laps = (ac.getSession(sim.currentSessionIndex).laps or 0) - formationLaps()
  if laps > 0 then
    local lap = car.lapCount - formationLaps()
    return lap <= laps - 2 and lap >= math.min(math.floor(laps * shareOf(i)), laps - 2)
  end
  local t, left, lapMs = sinceStart(), sim.sessionTimeLeft, car.previousLapTimeMs
  return left ~= nil and lapMs > 0 and left > 2 * lapMs and t / (t + left) >= shareOf(i)
end

-- Under this a car stands at its box.
local STOPPED_KMH = 2

-- An AI on one dry compound: called in once, again each lap it did not come,
-- never while the pit road is closed to it nor under a mandatory stop, which
-- calls it itself; at whatever stop it makes, the game's included, the next dry
-- set fitted — standing at its box, as asked for on the track the tyres change
-- there and then (seen in the game).
function M.watch(i, car, s)
  if not car.isInPit then s.tyresFitted = nil end
  if not sinceStart() or car.isRaceFinished or not compoundsOwed(s) then return end
  if car.isInPit then
    if s.tyresFitted or car.speedKmh >= STOPPED_KMH then return end
    s.tyresFitted = true
    local set = M.nextDry(i)
    if set then physics.setAITyres(i, set) end
  elseif not rules.mandatory_stop and not car.isInPitlane and s.tyreCall ~= car.lapCount
    and isTime(i, car) and pitRoad(car) == 'open' then
    s.tyreCall = car.lapCount
    if M.nextDry(i) then physics.setAIPitStopRequest(i, true) end
  end
end

-- `r`: what the referee gives, once, as its script ends: the rules, whether a
-- car still owes a compound, the race time, the formation laps the game counts,
-- and the pit road's state for a car.
function M.install(r)
  rules, compoundsOwed, sinceStart = r.rules, r.compoundsOwed, r.sinceStart
  formationLaps, pitRoad = r.formationLaps, r.pitRoad
end

return M
