-- The relays of a crew (DISC§6.2). AC changes no driver offline: at each
-- stop an AI takes the level of the teammate with the most driving time to
-- make up (its name stays the car's: CSP renames the player only). The
-- player is offered to hand over at the stop: the car goes on under the
-- teammate's name on autopilot, and the player takes the wheel back at a
-- later stop. Each stint is noted at the stop that ends it, and at the
-- finish: Pit Box judges the driving times on the way back.
--
-- The referee's script (`pitbox_referee.lua`) runs it once a frame, car by
-- car, and gives it what it needs (`M.install`).

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, canAct, note, tell, raceStart, driving, DRIVE_THROUGH_S

-- A car's crew of two or more (DISC§6.2); nil for a driver alone.
function M.crewOf(i)
  local c = rules.crews and rules.crews[i + 1]
  return c and #c > 1 and c or nil
end

local handOver = ac.ControlButton('Pit Box/Hand over', { keyboard = { key = ui.KeyIndex.H, ctrl = true } })
-- A lap and a half before a limit, the car is called in.
local CALL_LAPS = 1.5

-- Each car's own name and level, read the first time it is seen: a session
-- that renamed the player must not leave its name behind.
local own = {}
function M.know(i, car)
  if not own[i] then own[i] = { name = ac.getDriverName(i), level = car.aiLevel } end
  return own[i]
end

-- What a driving time over its limit costs at the finish, as
-- `stewarding::judge_driving` counts it: a drive-through's time up to five
-- minutes over, a stop-and-go's beyond.
local STINT_GRACE_MS = 5 * 60000
local function overCost(ms, limit)
  if not limit or ms <= limit then return 0 end
  return ms - limit <= STINT_GRACE_MS and DRIVE_THROUGH_S or DRIVE_THROUGH_S + 10
end

local function endStint(car, s)
  local ms = math.floor(sim.currentSessionTime - s.stintStart)
  local before = s.driven[s.seat] or 0
  s.driven[s.seat] = before + ms
  note(car, 'stint', { driver = s.seat - 1, ms = ms })
  s.stintStart, s.overSaid = sim.currentSessionTime, false
  -- The player's crew: what the stint costs, said and counted now. A
  -- driver's total is counted the stint it goes over, at what it is over by
  -- then. shortcut: Pit Box judges the total at the finish, which may cost
  -- more if the driver drives on; upgrade if a crew is seen to.
  if car.index ~= 0 or not driving then return end
  local cost = overCost(ms, driving.max_stint_ms)
  if driving.max_driver_ms and before <= driving.max_driver_ms then
    cost = cost + overCost(s.driven[s.seat], driving.max_driver_ms)
  end
  if cost > 0 then
    s.dueSeconds = s.dueSeconds + cost
    tell(car, string.format('Driving time: over the maximum, +%d s at the finish', cost), 'bad',
      { said = string.format('over the maximum · +%d s', cost) })
  end
end

-- The teammate with the most driving time to make up: the least driven.
function M.nextSeat(crew, s)
  local best = nil
  for k = 1, #crew do
    if k ~= s.seat and (not best or (s.driven[k] or 0) < (s.driven[best] or 0)) then best = k end
  end
  return best
end

function M.seatName(crew, i, k)
  return (k ~= 1 and crew[k].name ~= '') and crew[k].name or own[i].name
end

local function seatLevel(crew, i, k)
  return crew[k].ai_level and crew[k].ai_level / 100 or own[i].level
end

local function takeSeat(i, car, s, crew, k)
  s.seat, s.changed = k, true
  if i == 0 then
    local mine = k == 1
    physics.setCarAutopilot(not mine, true)
    physics.setDriverName(M.seatName(crew, i, k))
    tell(car, mine and 'You have the wheel' or ('Handed over to ' .. M.seatName(crew, i, k)))
  else
    local level = seatLevel(crew, i, k)
    if level and level >= 0 then physics.setAILevel(i, level) end
  end
end

-- How long the current stint may still run, in milliseconds; nil: no limit.
function M.stintLeft(s)
  if not driving then return nil end
  local elapsed = sim.currentSessionTime - s.stintStart
  local left = nil
  local function cap(limit, used)
    if limit then
      local l = limit - used
      left = left and math.min(left, l) or l
    end
  end
  cap(driving.max_stint_ms, elapsed)
  cap(driving.max_driver_ms, (s.driven[s.seat] or 0) + elapsed)
  return left
end

function M.watch(i, car, s, crew)
  -- The first stint starts with the race: at the green of a rolling start,
  -- the formation lap driven by nobody's clock (seen on the bench: a stint
  -- all but used up at the green).
  if not s.stintStart then
    s.stintStart = raceStart()
    return
  end
  if car.isRaceFinished then
    if not s.finished then
      s.finished = true
      endStint(car, s)
    end
    return
  end
  -- Before a limit: an AI or the autopilot called in, the player warned.
  local left = M.stintLeft(s)
  local lap = car.previousLapTimeMs > 0 and car.previousLapTimeMs or 120000
  -- Past a limit: said once a stint, whoever drives. Not in the pit lane:
  -- the car is coming in, and until the hand-over the time left is still
  -- the outgoing driver's (seen on the bench: the next teammate's call used
  -- up at the stop, who then drove on for sixteen minutes).
  local boxing = car.isInPitlane
  if left and left < 0 and not s.overSaid and not boxing then
    s.overSaid = true
    tell(car, 'Driving time: over the maximum, box now', 'bad', { said = 'box now' })
  end
  -- A limit too short to drive a lap and come in by (a 24 h's stint brought
  -- to a short race): no call, which would box the car every lap; the time
  -- over is judged at the finish.
  local reachable = left and left + (sim.currentSessionTime - s.stintStart) >= (CALL_LAPS + 1) * lap
  if reachable and left < CALL_LAPS * lap and not s.relayCalled and not boxing then
    s.relayCalled = true
    if i == 0 and s.seat == 1 then
      tell(car, 'Driving time: box within two laps', 'warn', { said = 'box within two laps' })
    elseif canAct then
      physics.setAIPitStopRequest(i, true)
      if i == 0 then tell(car, 'Driving time: your teammate boxes this lap', 'warn', { said = 'teammate boxes this lap' }) end
    end
  end
  if car.isInPit and not s.inPit then
    endStint(car, s)
    s.relayCalled, s.offered = false, false
    if i ~= 0 and canAct then takeSeat(i, car, s, crew, M.nextSeat(crew, s)) end
  end
  -- The player's car at its stop: hand over, or take the wheel back.
  if i == 0 and car.isInPit and canAct then
    local target = s.seat == 1 and M.nextSeat(crew, s) or 1
    if not s.offered then
      s.offered = true
      -- An obligation: missed, the stop serves no relay.
      tell(car, s.seat == 1 and ('Ctrl+H: hand over to ' .. M.seatName(crew, i, target)) or 'Ctrl+H: take the wheel',
        'warn')
    end
    if handOver:pressed() then takeSeat(i, car, s, crew, target) end
  end
end

-- Qualifying by driver (DISC§11.3): in each qualifying session, the driver
-- of that rank in each crew drives — an AI at its level; in the player's car
-- the player, under a human teammate's name, or an AI teammate on autopilot,
-- or nobody when its time is simulated (Pit Box sets it on the way back).
-- A class may impose its qualifier (DISC§12.2): `drivers` names each car's,
-- 0-based, -1 when the rank decides. Every other session starts with each
-- car's own driver.
function M.seatForSession(i, car, s)
  local crew = M.crewOf(i)
  if not crew or not canAct then return end
  local q = rules.qualifying
  local index = q and q.index_by_session[sim.currentSessionIndex + 1]
  local imposed = index and q.drivers and q.drivers[i + 1]
  local seat = (imposed and imposed >= 0) and imposed + 1 or index and (index % #crew) + 1 or 1
  s.seat = seat
  local name = M.seatName(crew, i, seat)
  if i ~= 0 then
    local level = seatLevel(crew, i, seat)
    if level and level >= 0 then physics.setAILevel(i, level) end
    return
  end
  local ai = seat ~= 1 and not crew[seat].human
  local simulated = ai and q.teammate == 'simulated'
  physics.setCarAutopilot(ai and not simulated, true)
  physics.setDriverName(name)
  if simulated then
    tell(car, name .. ': time simulated, you may leave the session')
  elseif ai then
    tell(car, name .. ' qualifies on autopilot')
  elseif seat ~= 1 then
    tell(car, name .. ' qualifies: your turn at the wheel')
  end
end

-- `r`: what the referee gives, once, as its script ends: the rules and the
-- journal, when the race started (`raceStart`), a drive-through's time.
function M.install(r)
  rules, canAct, note, tell = r.rules, r.canAct, r.note, r.tell
  raceStart, DRIVE_THROUGH_S = r.raceStart, r.DRIVE_THROUGH_S
  driving = rules.driving
end

return M
