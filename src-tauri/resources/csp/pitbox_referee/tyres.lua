-- The tyre sets of a car, as CSP names them: which are dry, which to fit next;
-- and the stops of an AI for its tyres where two dry compounds are due (DISC§6),
-- which AC's AI does not make of itself.
--
-- The referee's script (`pitbox_referee.lua`) runs `watch` once a frame, AI by
-- AI, and gives it what it needs (`M.install`).

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, compoundsOwed, wet, sinceStart, formationLaps, pitRoad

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

-- The wear curve of the set fitted on car `i` (`WEAR_CURVE` of its
-- `tyres.ini`: percent of grip by `tyreVirtualKM`), read once a set; false when
-- its files do not give one.
local curves = {}
local function curveOf(i, set)
  local key = i .. ':' .. set
  if curves[key] == nil then
    -- Never seen in the game: a file it could not read must not stop the referee.
    local ok, curve = pcall(function()
      local ini, nth = ac.INIConfig.carData(i, 'tyres.ini'), set == 0 and '' or '_' .. set
      local front, rear = ini:tryGetLut('FRONT' .. nth, 'WEAR_CURVE'), ini:tryGetLut('REAR' .. nth, 'WEAR_CURVE')
      return front and rear and { front = front, rear = rear }
    end)
    curves[key] = ok and curve or false
  end
  return curves[key]
end

-- The grip left in the most worn tyre of car `i`, 1 when new; nil when its
-- files do not say.
function M.gripOf(i, car)
  local curve = curveOf(i, car.compoundIndex)
  if not curve then return nil end
  local least = 1
  for k = 0, 3 do
    local percent = (k < 2 and curve.front or curve.rear):get(car.wheels[k].tyreVirtualKM)
    if percent > 0 then least = math.min(least, percent / 100) end
  end
  return least
end

-- How far car `car` is in the race at the end of its lap, from 0 to 1, and the
-- laps it has left, this one included; nil while a race on time cannot tell.
local function progress(car)
  local laps = (ac.getSession(sim.currentSessionIndex).laps or 0) - formationLaps()
  if laps > 0 then
    local lap = car.lapCount - formationLaps()
    return (lap + 1) / laps, laps - lap
  end
  local t, left, lapMs = sinceStart(), sim.sessionTimeLeft, car.previousLapTimeMs
  if not left or lapMs <= 0 then return nil end
  return t / (t + left), left / lapMs
end

-- Under this a tyre is worn: RSS's curves hold 97 % for half its life, then fall.
local WORN = 0.95
-- What a stop costs, and what the grip lost costs a lap: half its share of the
-- lap time (seen: 1.5 s of 75 s on ultrasofts five laps old).
local STOP_MS, LAP_SHARE = 30000, 0.5

-- Whether car `i` is to be called in, at least one lap left after the stop:
-- called, an AI comes in at the end of its lap (seen in the game). Owing a
-- compound, at its share of the race, sooner on worn tyres; owing none, once
-- new tyres would win back more than the stop costs.
local function isTime(i, car, owed)
  local at, left = progress(car)
  if not at or left < 2 then return false end
  if owed and (at > shareOf(i) or left < 3) then return true end
  local grip = M.gripOf(i, car)
  if not grip then return false end
  if owed then return grip < WORN end
  return (1 - grip) * LAP_SHARE * car.bestLapTimeMs * (left - 1) > STOP_MS
end

-- Under this a car stands at its box.
local STOPPED_KMH = 2

-- An AI on one dry compound, or on worn tyres: called in once, again each lap
-- it did not come, never while the pit road is closed to it nor under a
-- mandatory stop, which calls it itself. The next dry set is fitted at the stop
-- it was called for, and while it owes a compound at whatever stop it makes —
-- standing at its box, as asked for on the track the tyres change there and
-- then (seen in the game).
function M.watch(i, car, s)
  if not car.isInPit then
    -- Asked for and not fitted: not called in again for it each lap.
    if s.tyresFitted and car.compoundIndex ~= s.tyresFitted then s.tyresRefused = true end
    s.tyresFitted = nil
  end
  if not rules.two_dry_compounds or wet() or not sinceStart() or car.isRaceFinished then return end
  local owed = compoundsOwed(s)
  if car.isInPit then
    if s.tyresFitted or not (owed or s.tyreCall) or car.speedKmh >= STOPPED_KMH then return end
    s.tyresFitted, s.tyreCall = M.nextDry(i), nil
    if s.tyresFitted then physics.setAITyres(i, s.tyresFitted) end
  elseif not s.tyresRefused and not rules.mandatory_stop and not car.isInPitlane and s.tyreCall ~= car.lapCount
    and isTime(i, car, owed) and pitRoad(car) == 'open' and M.nextDry(i) then
    s.tyreCall = car.lapCount
    physics.setAIPitStopRequest(i, true)
  end
end

-- `r`: what the referee gives, once, as its script ends: the rules, whether a
-- car still owes a compound, whether the race was wet, the race time, the formation laps the game counts,
-- and the pit road's state for a car.
function M.install(r)
  rules, compoundsOwed, wet, sinceStart = r.rules, r.compoundsOwed, r.wet, r.sinceStart
  formationLaps, pitRoad = r.formationLaps, r.pitRoad
end

return M
