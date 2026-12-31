-- The mandatory stops (DISC§6.1). Pit Box judges them on the way back
-- (`stewarding::judge_stops`); the app judges them the same way during
-- the race only to call the stop-and-go, which is served in the race. The
-- stops that count are the first `count` begun in the window, then the
-- earliest others; the first one short by a second or less takes the lighter
-- sanction, once.
--
-- The referee's script (`pitbox_referee.lua`) runs it once a frame, car by
-- car, and gives it what it needs (`M.install`).

local relays = require('relays')

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, canAct, note, tell, stateOf, sinceStart, formationLaps, stopAndGo, gameDrives
-- The window closed, this session: said and judged once.
local windowClosed = false

local STOP_TOLERANCE_MS = 1000

local function minOf(i)
  local stop = rules.mandatory_stop
  local by = stop.min_ms_by_car
  return (by and by[i + 1]) or stop.min_ms
end

-- A car's progress in the race, in permille of its racing laps (DISC§6.1);
-- nil in a race run on time.
local function permilleOf(car)
  local laps = (ac.getSession(sim.currentSessionIndex).laps or 0) - formationLaps()
  if laps <= 0 then return nil end
  return math.floor(1000 * math.max(0, car.lapCount - formationLaps()) / laps)
end

function M.byDistance(stop)
  return stop.from_percent and stop.to_percent
end

-- Where a car stands against the window, and the window, in one unit: race
-- time, or permille of the distance.
function M.windowAt(stop, car)
  if M.byDistance(stop) then return permilleOf(car), stop.from_percent * 10, stop.to_percent * 10 end
  return sinceStart(), stop.from_ms, stop.to_ms
end

-- The window closes on the leader: by time for all at once, by distance
-- when the car furthest on passes its end.
local function windowOver(stop)
  -- At the latest when the leader finishes: no stop can be made after it.
  for i = 0, sim.carsCount - 1 do
    if ac.getCar(i).isRaceFinished then return true end
  end
  if not M.byDistance(stop) then return (sinceStart() or 0) >= stop.to_ms end
  local lead = 0
  for i = 0, sim.carsCount - 1 do
    lead = math.max(lead, permilleOf(ac.getCar(i)) or 0)
  end
  return lead >= stop.to_percent * 10
end

-- The kilometres of each tyre, to count those changed at a stop: a new tyre
-- starts again from nothing. Nil when the game does not say.
function M.tyreKms(car)
  local wheels = car.wheels
  if not wheels then return nil end
  local kms = {}
  for k = 0, 3 do
    local km = wheels[k] and wheels[k].tyreVirtualKM
    if not km then return nil end
    kms[k] = km
  end
  return kms
end

local function tyresChanged(before, car)
  local after = before and M.tyreKms(car)
  if not after then return nil end
  local n = 0
  for k = 0, 3 do
    if after[k] < before[k] then n = n + 1 end
  end
  return n
end

local function sanction(car, which, shortMs)
  local missing = math.ceil(shortMs / 1000)
  local t = which.type
  if t == 'stop_and_go' then
    stopAndGo(car, which.seconds)
  elseif t == 'stop_and_go_of_missing' then
    if missing > 0 then stopAndGo(car, missing) end
  elseif t == 'seconds' or t == 'seconds_plus_missing' then
    local added = which.seconds + (t == 'seconds_plus_missing' and missing or 0)
    local s = stateOf(car.index)
    s.dueSeconds = s.dueSeconds + added
    tell(car, string.format('Mandatory stop: +%d s at the finish', added), 'bad',
      { said = string.format('mandatory stop · +%d s', added) })
  end
end

local function judgeStop(car, s, made, inside)
  local stop = rules.mandatory_stop
  local sanctions = stop.sanctions
  if not inside then sanction(car, sanctions.outside, 0) end
  local measured = stop.measure == 'pit_lane' and made.lane_ms or made.stationary_ms
  local short = minOf(car.index) - measured
  if short <= 0 then return end
  if short <= STOP_TOLERANCE_MS and s.joker then
    s.joker = false
    sanction(car, sanctions.short_within_second, short)
  else
    sanction(car, sanctions.short, short)
  end
end

-- The window closed: the stops begun outside it make up for the ones missing.
local function judgeOutside(car, s)
  local made = math.max(0, math.min((rules.mandatory_stop.count or 1) - s.inside, #s.stopsOutside))
  for k = 1, made do
    judgeStop(car, s, s.stopsOutside[k], false)
  end
  s.judgedOutside = made
end

-- A stop measured through the pit lane (DISC§6.1): how long the car stood at
-- its box, an AI held there for the stop-and-go it owes or, under `stop`,
-- the mandatory stop's minimum. A stop long enough serves the first
-- stop-and-go waiting; any other is returned, measured, as the car leaves
-- the pit lane. `t`: the race time.
function M.measure(i, car, s, stop, t)
  if car.isInPitlane and not s.inPitlane then
    s.laneEnteredAt, s.laneClock, s.stationary, s.changed = t, sim.currentSessionTime, nil, false
    s.laneDistance, s.laneTyres = permilleOf(car), M.tyreKms(car)
  end
  if car.isInPit and not s.inPit then
    s.boxSince = sim.currentSessionTime
    if gameDrives(i) and canAct then
      local hold = not s.heldAtEntry and s.stopAndGo[1]
      if not hold and stop then
        -- Measured through the pit lane: the way out takes about as long as
        -- the way in did.
        local lane = stop.measure == 'pit_lane' and 2 * (sim.currentSessionTime - (s.laneClock or 0)) or 0
        hold = math.max(0, minOf(i) - lane) / 1000
      end
      if hold and hold > 0 then physics.setAIStopCounter(i, hold + 0.5) end
    end
  elseif s.inPit and not car.isInPit and s.boxSince then
    s.stationary = (s.stationary or 0) + sim.currentSessionTime - s.boxSince
    s.boxSince = nil
  end
  -- A stop is noted on the way out of the pit lane, once it is measured
  -- through it; a stop long enough serves the first stop-and-go waiting.
  if s.inPitlane and not car.isInPitlane and s.stationary then
    local made = {
      from_start_ms = math.max(0, math.floor(s.laneEnteredAt or t)),
      stationary_ms = math.floor(s.stationary),
      lane_ms = math.floor(sim.currentSessionTime - (s.laneClock or sim.currentSessionTime)),
      serving = false,
      driver_changed = s.changed,
      distance_permille = s.laneDistance,
      tyres_changed = tyresChanged(s.laneTyres, car),
    }
    s.stationary = nil
    if not s.heldAtEntry and s.stopAndGo[1] and made.stationary_ms >= s.stopAndGo[1] * 1000 then
      table.remove(s.stopAndGo, 1)
      table.remove(s.stopAndGoDue, 1)
      made.serving = true
      note(car, 'stop', made)
      note(car, 'stop_and_go_served', {})
      tell(car, 'Stop-and-go served', 'good')
      return nil
    end
    return made
  end
end

function M.watch(i, car, s)
  local stop = rules.mandatory_stop
  local count = stop.count or 1
  local t = sinceStart()
  if not t then return end
  -- Stop k is called at its share of the window: the player told, an AI
  -- called in if it has not made it yet.
  local at, from, to = M.windowAt(stop, car)
  if at and s.called < count and at >= from + s.called * (to - from) / count then
    s.called = s.called + 1
    if car.index == 0 then
      if s.called == 1 then
        tell(car, string.format('Mandatory stop: window open, %d stop(s)', count))
      end
    end
    if gameDrives(i) and canAct and s.inside < s.called then
      physics.setAIPitStopRequest(i, true)
    end
  end
  local made = M.measure(i, car, s, stop, t)
  if made then
    note(car, 'stop', made)
    -- Too few tyres changed: not a mandatory stop. Uncounted, it counts.
    if made.tyres_changed and made.tyres_changed < (stop.min_tyres or 0) then
      tell(car, string.format('Mandatory stop: %d tyres to change, not counted', stop.min_tyres), 'warn')
      return
    end
    -- As `stewarding::judge`: where the rule wants a driver change, a crew's
    -- stop without one is no mandatory stop (seen on the bench: counted 1/2).
    if stop.driver_change and relays.crewOf(car.index) and not made.driver_changed then
      tell(car, 'Mandatory stop: no driver change, not counted', 'warn')
      return
    end
    local inside
    if M.byDistance(stop) then
      inside = made.distance_permille ~= nil and made.distance_permille >= from and made.distance_permille < to
    else
      inside = made.from_start_ms >= stop.from_ms and made.from_start_ms < stop.to_ms
    end
    if inside and s.inside < count then
      s.inside = s.inside + 1
      judgeStop(car, s, made, true)
    elseif not inside then
      if windowClosed then
        if s.inside + s.judgedOutside < count then
          s.judgedOutside = s.judgedOutside + 1
          judgeStop(car, s, made, false)
        end
      else
        s.stopsOutside[#s.stopsOutside + 1] = made
      end
    end
  end
end

-- Closes the window once it is over: every car's stops outside it judged.
-- `states`: each car's state, by index.
function M.watchWindow(states)
  local stop = rules.mandatory_stop
  if stop and not windowClosed and sinceStart() and windowOver(stop) then
    note(ac.getCar(0), 'stop_window_closed', {})
    windowClosed = true
    for i, s in pairs(states) do
      local car = ac.getCar(i)
      judgeOutside(car, s)
      -- As `judge_stops`: a stop still missing once the window has closed disqualifies.
      if s.inside + s.judgedOutside < (stop.count or 1) then
        s.missedStop = true
        tell(car, 'Mandatory stop missed: disqualified at the finish', 'bad', { said = 'stop missed · disqualified' })
      end
    end
  end
end

-- A session starts: its window open again.
function M.reset()
  windowClosed = false
end

-- `r`: what the referee gives, once, as its script ends: the rules and the
-- journal, a car's state, the race time (`sinceStart`), the formation laps
-- the game counts, and the stop-and-go a stop may cost.
function M.install(r)
  rules, canAct, note, tell = r.rules, r.canAct, r.note, r.tell
  stateOf, sinceStart, formationLaps, stopAndGo = r.state, r.sinceStart, r.formationLaps, r.stopAndGo
  gameDrives = r.gameDrives
end

return M
