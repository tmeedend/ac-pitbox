-- Rolling start, stage ends and the safety car (DISC§6.3, DISC§6.4, DISC§4.8):
-- one mechanism. The AI are held at one pace, each car keeping its gap to the
-- one it follows, then released together when the leader crosses the line —
-- at a rolling start the first AI over it, never the player alone.
-- The player is told, not held: past the car they follow at the green of a
-- rolling start is a jump start, and so is a leader that ran away from the
-- car behind it; past the car they follow under the safety car is a pass
-- under it. Without physics access nobody is held, and nobody is judged.
-- The virtual safety car (DISC§6.4) holds each car where it is instead, all at
-- one speed, for an incident soon cleared.
--
-- The referee's script (`pitbox_referee.lua`) runs it once a frame of a race
-- and gives it what it needs (`M.install`); it keeps the state of the pacing.

local lex = require('lexicon')

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, canAct, note, tell, stateOf, lineAt, raceStarts, wrap, ahead, formationLaps
local driveThrough, stopAndGo, blackFlag, jumped, retire
local JUMP_M, PERIOD_STOP_AND_GO_S

-- The pace of a formation lap, km/h — a neutralisation's own is `racePace`'s —,
-- and the gap each car keeps to the one it follows, metres.
local PACE_KMH = 90
local PACE_GAP_M = 15
-- How far ahead of the car behind it a car with none to follow may be at
-- the green, metres: further, it did not wait for the field.
local LEAD_MARGIN_M = 50
-- The restart is the leader's second passage on the line once the track is
-- clear: the lap under way, then the one « Safety car in this lap » opens.
local CAUTION_LAPS = 2
-- What CSP documents to lift `setAITopSpeed`'s limit.
local NO_LIMIT_KMH = 1e9
-- How much longer than a race lap a neutralised one takes, in percent, when the
-- ruleset sets none (`stewarding::SAFETY_CAR_SLOWER_PERCENT`).
local SLOWER_PERCENT = 35
-- The virtual safety car: past this, the incident is not a short one and the
-- safety car comes out — not sourced: the race director decides (DISC§6.4) —;
-- its end is said this long before the green, 10 to 15 s in the rules.
local VIRTUAL_MS = 30000
local VIRTUAL_END_MS = 12000
-- The player's ground is counted this long after it is called: the time to
-- react and brake from full speed.
local VIRTUAL_BRAKE_MS = 5000
-- An AI still stopped on the track this long after the safety car came out is
-- taken away, as marshals would: the race would never restart.
local MARSHALS_MS = 60000
-- Slower than this, out of the pit lane, for that long: a car stopped on the
-- track, the serious incident that calls the safety car out.
M.STOPPED_KMH = 10
M.STOPPED_MS = 10000

-- { kind = 'formation', 'safety_car' or 'virtual', order = car indices,
-- files = 1 or 2, kmh = the pace held, since = when it began, green = the
-- leader's lap count that ends it (nil: the track not clear yet),
-- pitsClosedUntil = the leader's
-- lap count that reopens the pits (nil: open), gap = the player's gap to the
-- car they follow at the last frame }; nil while racing.
local paced = nil
local formationDone = false
local stagesDone = 0
-- A serious incident seen, or the player's call, waiting for the safety car.
local incident = false
local requested = false
-- No safety car in the period (DISC§6.6): an incident or the player's call
-- shows yellow flags instead, until the leader has run `YELLOW_LAPS` more;
-- nobody is held nor judged. The leader's lap count that clears them.
local YELLOW_LAPS = 1
local yellowUntil = nil

-- The lap each car was on when last seen away from the line.
local lapAway = {}
local NEAR_LINE = 0.005
local function lapShare(car)
  return (car.splinePosition - (lineAt() or 0)) % 1
end

-- The laps run, the one under way as its share from where the counter ticks.
-- A counter that ticks a frame before that point is not a lap more: the safety
-- car called in that frame took the car for one a lap ahead, and let it run
-- round the whole field at full speed (seen on the bench).
local function progress(car)
  local share = lapShare(car)
  local early = share > 1 - NEAR_LINE and lapAway[car.index] == car.lapCount - 1
  return car.lapCount + share - (early and 1 or 0)
end
M.progress = progress

-- Whether the game drives car `i`: an AI, or the player's car on autopilot,
-- held and called in as an AI is.
function M.gameDrives(i)
  return i ~= 0 or ac.getCar(0).isAIControlled == true
end

-- The player's car, once held on autopilot, is let go even if the player has
-- taken the wheel back since.
local playerHeld = false
local function holds(i)
  if i == 0 and M.gameDrives(0) then playerHeld = true end
  return i ~= 0 or playerHeld
end

local function setPace(i, kmh)
  if holds(i) and canAct and physics.setAITopSpeed then physics.setAITopSpeed(i, kmh) end
end

-- One file, or two side by side: -0.5 to the left of the line, 0.5 right.
local function setFile(i, offset)
  if holds(i) and canAct and physics.setAISplineOffset then physics.setAISplineOffset(i, offset, offset ~= 0) end
end

-- Every car held let go, in the queue or not: one left out crawled for the rest of
-- the race (seen in the game, Imola).
local function releaseAll()
  for i = 0, sim.carsCount - 1 do
    setPace(i, NO_LIMIT_KMH)
    setFile(i, 0)
  end
end

-- The race pace, measured: the mean speed of the cars racing in each
-- hundredth of the lap, `{ sum, n }`.
local SLICES = 100
local measured = {}
local function measure()
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.isConnected and M.running(car) and not car.isRaceFinished and car.wheelsOutside < 4 then
      local k = math.floor(car.splinePosition % 1 * SLICES)
      local m = measured[k] or { sum = 0, n = 0 }
      m.sum, m.n = m.sum + car.speedKmh, m.n + 1
      measured[k] = m
    end
  end
end

-- The time of a lap at the race pace held under `limit` km/h, in hours per
-- kilometre of track; nil until half the lap has been measured.
local function lapUnder(limit)
  local time, n = 0, 0
  for _, m in pairs(measured) do
    time, n = time + 1 / math.min(m.sum / m.n, limit), n + 1
  end
  return n >= SLICES / 2 and time / n or nil
end

-- NASCAR publishes a speed for each of its tracks (`rules.safety_car.mph`).
-- For another one, by its length as the published ones go — not a sourced
-- rule (DISC§6.4) —: up to so many miles, so many mph; a road course, long
-- and raced at a low average, takes theirs.
local OVALS = { { 0.7, 35 }, { 1, 45 }, { 1.4, 50 }, { 1.99, 55 }, { 2.4, 65 }, { math.huge, 70 } }
local ROAD_MPH, ROAD_MILES, ROAD_RACED_KMH = 45, 1.4, 200
local MILE_M = 1609.344
local function stockCarMph()
  local miles = sim.trackLengthM / MILE_M
  local lap = lapUnder(math.huge)
  if miles > ROAD_MILES and lap and 1 / lap < ROAD_RACED_KMH then return ROAD_MPH end
  for _, o in ipairs(OVALS) do
    if miles <= o[1] then return o[2] end
  end
end

-- The pace of a neutralisation, km/h: the published speed in stock car, else
-- the top speed that makes a lap at the race pace `slower_percent` longer (a
-- car slower than it in a corner stays so). Too early in the race to have
-- measured one, the formation lap's.
local function racePace()
  local variant = rules.safety_car or {}
  if rules.stock_car then return (variant.mph or stockCarMph()) * MILE_M / 1000 end
  local lap = lapUnder(math.huge)
  if not lap then return PACE_KMH end
  local goal = lap * (1 + (variant.slower_percent or SLOWER_PERCENT) / 100)
  local low, high = 1, 1000
  for _ = 1, 30 do
    local mid = (low + high) / 2
    if lapUnder(mid) > goal then low = mid else high = mid end
  end
  return math.floor(high + 0.5)
end

-- The lap a stage ends on, as `standings::stage_lap` counts it.
local function stageLap(share, laps)
  local formation = formationLaps()
  return formation + math.max(1, math.floor((laps - formation) * share + 0.5))
end

local function runningOrder()
  local order = {}
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.isConnected then order[#order + 1] = i end
  end
  table.sort(order, function(a, b) return ac.getCar(a).racePosition < ac.getCar(b).racePosition end)
  return order
end

-- Under way: neither stopped nor in the pit lane.
function M.running(car)
  return not car.isInPitlane and car.speedKmh >= M.STOPPED_KMH
end

-- A car's place in the queue, in laps: its progress, plus the laps it is down
-- and keeps (`paced.shift`), so that a lapped car that stays sits where it
-- runs on the track, and one that takes its lap back has a lap to make up.
local function queued(i)
  if paced.run then return paced.run[i] end
  return progress(ac.getCar(i)) + (paced.shift[i] or 0)
end

-- The queue behind the safety car, led by the first car still running (a
-- stopped leader does not lead it), then each car in the order it runs
-- behind it on the track, lapped cars where they are. The lapped cars that
-- take their lap back (`unlap`: all, `lucky_dog`: the first of them) go to
-- the back of it instead, and drive round, past the leader, to get there. A
-- car ahead of the leader in the race, stopped or in the pit lane at the call,
-- is last in the order but keeps its lead: under way again, it leads at the
-- pace, where it once lapped the field at full speed. Returns the order and
-- the laps each car keeps down.
local function queueOrder(lapped)
  local race = runningOrder()
  local leader = ac.getCar(race[1])
  for _, i in ipairs(race) do
    if M.running(ac.getCar(i)) then
      leader = ac.getCar(i)
      break
    end
  end
  local queue, tail, shift, rel = {}, {}, {}, {}
  for _, i in ipairs(race) do
    local behind = progress(leader) - progress(ac.getCar(i))
    if behind >= 1 and (lapped == 'unlap' or (lapped == 'lucky_dog' and #tail == 0)) then
      tail[#tail + 1] = i
    else
      shift[i] = math.max(0, math.floor(behind))
      rel[i] = behind % 1
      queue[#queue + 1] = i
    end
  end
  table.sort(queue, function(a, b) return rel[a] < rel[b] end)
  for _, i in ipairs(tail) do queue[#queue + 1] = i end
  return queue, shift
end

local function startPacing(kind, green, files, order, shift)
  paced = { kind = kind, order = order, files = files, green = green, shift = shift or {},
    kmh = kind == 'formation' and PACE_KMH or kind == 'virtual' and rules.safety_car.virtual_kmh or racePace(),
    since = sim.currentSessionTime }
  if kind == 'formation' then
    -- Laps driven, counted from the pole's grid slot: nobody has a lap yet,
    -- and the lap counter and the spline need not start at the same place
    -- (seen in the game: a jump start longer than the track).
    local pole = ac.getCar(order[1]).splinePosition
    paced.at, paced.run, paced.from = {}, {}, {}
    for _, i in ipairs(order) do
      paced.at[i] = ac.getCar(i).splinePosition
      paced.run[i] = wrap(paced.at[i] - pole)
      paced.from[i] = paced.run[i]
    end
  end
  for k, i in ipairs(paced.order) do
    setFile(i, files == 2 and (k % 2 == 1 and -0.5 or 0.5) or 0)
  end
end

-- The car `k` of the queue follows: the nearest one ahead in its file that is
-- still ahead on the track; under the safety car, the nearest one running — a
-- car passed while stopped or in the pit lane is not waited for.
local function followedBy(k)
  if paced.kind == 'safety_car' then
    -- Whatever its place in the queue: a car out of the pits joins it where
    -- it comes out.
    local best, mine = nil, queued(paced.order[k])
    for _, f in ipairs(paced.order) do
      if M.running(ac.getCar(f)) and queued(f) > mine and (not best or queued(f) < queued(best)) then best = f end
    end
    return best
  end
  local j = k - paced.files
  while j >= 1 do
    local f = paced.order[j]
    local ok = true
    -- A player who left their place on the formation lap is not chased.
    if f == 0 and paced.kind == 'formation' then
      ok = (queued(0) - queued(paced.order[k])) * sim.trackLengthM <= PACE_GAP_M + LEAD_MARGIN_M
    end
    if ok and queued(f) > queued(paced.order[k]) then return f end
    j = j - paced.files
  end
  return nil
end

-- Each car at the pace, up to 4/9 faster when it lags the car it follows, a
-- third slower when it closes on it; under the virtual safety car, at the pace
-- alone, where it is. Past the flag, free.
local function holdPace()
  local pace = paced.kmh
  for k, i in ipairs(paced.order) do
    local followed = paced.kind ~= 'virtual' and followedBy(k)
    local kmh = pace
    if ac.getCar(i).isRaceFinished then
      kmh = NO_LIMIT_KMH
    elseif followed then
      local gap = (queued(followed) - queued(i)) * sim.trackLengthM
      kmh = pace + math.max(-pace / 3, math.min(pace * 4 / 9, (gap - PACE_GAP_M) * 0.5))
    end
    setPace(i, kmh)
  end
end

-- Out of the queue: in the pit lane, or stopped for good.
local function gone(i)
  local s = stateOf(i)
  return ac.getCar(i).isInPitlane
    or s ~= nil and s.stoppedSince ~= nil and sim.currentSessionTime - s.stoppedSince >= M.STOPPED_MS
end

-- The car furthest ahead of those still in the queue, whose laps count: a
-- leader in its box for good never gave the green, and the AI stayed held.
local function queueLeader()
  local best
  for _, i in ipairs(paced.order) do
    if not gone(i) and (not best or queued(i) > queued(best)) then best = i end
  end
  return ac.getCar(best or paced.order[1])
end

-- The cars stopped on the track itself (`blockingSince`, the referee's).
local function blocking()
  local cars = {}
  for i = 0, sim.carsCount - 1 do
    local s, car = stateOf(i), ac.getCar(i)
    if s and s.blockingSince and car.isConnected and sim.currentSessionTime - s.blockingSince >= M.STOPPED_MS then
      cars[#cars + 1] = i
    end
  end
  return cars
end

-- Car `i`'s place in the queue.
local function placeOf(i)
  local k = 1
  while paced.order[k] and paced.order[k] ~= i do k = k + 1 end
  return k
end

-- Car `i`'s neighbour in its file, ahead (step -1) or behind (1), the
-- cars out of the queue skipped; nil without one.
local function neighbour(i, step)
  local j = placeOf(i) + step * paced.files
  while paced.order[j] and gone(paced.order[j]) do j = j + step * paced.files end
  return paced.order[j]
end

-- How far the player jumped at the green, metres, 0 if they did not: past the
-- car they follow, or, leading their file, away from the car behind beyond
-- the gap and the margin. The AI, held by the app, are not judged.
local function overshoot()
  local followed = neighbour(0, -1)
  if followed then
    local past = (queued(0) - queued(followed)) * sim.trackLengthM
    return past > JUMP_M and past or 0
  end
  local behind = neighbour(0, 1)
  if not behind then return 0 end
  return math.max(0, (queued(0) - queued(behind)) * sim.trackLengthM - PACE_GAP_M - LEAD_MARGIN_M)
end

-- The player leading the queue, the safety car's pace theirs to keep: further
-- since it came out than the pace allows, by a tenth and the margin, they
-- ran away from it.
local function ranAway()
  local lead = paced.lead
  if not lead then return false end
  local seconds = (sim.currentSessionTime - lead.time) / 1000
  local allowed = seconds * paced.kmh / 3.6 * 1.1 + LEAD_MARGIN_M
  return (progress(ac.getCar(0)) - lead.progress) * sim.trackLengthM > allowed
end

-- The cars the player has to let by to be at the tail of the field: those
-- behind them on their lap, under way and on the track, not in the pit road
-- and not stopped (DISC§6.6). Under the pace car only.
local function carsBehind()
  local me, n = queued(0), 0
  for _, i in ipairs(paced.order) do
    local gap = me - queued(i)
    if i ~= 0 and M.running(ac.getCar(i)) and gap > 0 and gap < 1 then n = n + 1 end
  end
  return n
end

local function green()
  -- After the safety car, passing is free from the line: only a rolling
  -- start judges the green itself.
  if paced.kind == 'formation' and rules.jump_start and canAct then
    local over = overshoot()
    if over > 0 then jumped(ac.getCar(0), over) end
  end
  if canAct and ranAway() then
    if rules.restart_disqualifies then
      blackFlag(ac.getCar(0), 'safety_car', 'Black flag: disqualified, jumped the restart')
    else
      driveThrough(ac.getCar(0), 'safety_car')
    end
  end
  -- Told to go to the tail of the field and still ahead of cars on the lead
  -- lap: the pass-through the series gives. The AI are never judged.
  local me = stateOf(0)
  if me and me.tail then
    me.tail = nil
    if canAct and not ac.getCar(0).isInPitlane and carsBehind() > 0 then driveThrough(ac.getCar(0), 'tail_of_field') end
  end
  releaseAll()
  if paced.kind == 'formation' then raceStarts() end
  note(ac.getCar(0), 'green', {})
  tell(ac.getCar(0), 'Green flag', 'info', { said = 'green flag', all = true })
  paced = nil
end

local function formation()
  formationDone = true
  startPacing('formation', formationLaps(), 2, runningOrder())
  note(ac.getCar(0), 'formation', { green_lap = formationLaps() })
  tell(ac.getCar(0), 'Formation lap: hold your place, green on the line', 'warn', { said = 'formation lap', all = true })
end

-- The virtual safety car's name: at a speed the rules fix, the full course
-- yellow of endurance and GT.
function M.virtualName()
  return rules.safety_car.virtual_kmh and 'Full course yellow' or 'Virtual safety car'
end

-- The virtual safety car (DISC§6.4): every car at the pace where it is, the
-- player told and judged on the ground covered (`ranAway`).
-- shortcut: a pass under it is not judged; upgrade if one is seen to pay.
local function virtualSafetyCar()
  startPacing('virtual', nil, 1, runningOrder())
  local me = ac.getCar(0)
  local fixed, closed = rules.safety_car.virtual_kmh, rules.safety_car.virtual_pits_closed
  note(me, 'virtual_safety_car', { pace_kmh = paced.kmh })
  tell(me, string.format('%s%s: hold %s', M.virtualName(), closed and ', pits closed' or '',
    fixed and lex.fixedSpeedText(fixed) or lex.speedText(paced.kmh)), 'warn', { said = M.virtualName():lower(), all = true })
end

-- The safety car out, in the ruleset's variant — a stage end takes the default
-- one when the ruleset has none —, until the track is clear then the end of
-- the leader's lap and one more.
local function safetyCar(reason)
  local variant = rules.safety_car or {}
  local order, shift = queueOrder(variant.lapped)
  local leader = ac.getCar(order[1])
  startPacing('safety_car', #blocking() == 0 and leader.lapCount + CAUTION_LAPS or nil, 1, order, shift)
  -- A stage break leaves the pits open: the stop is the point of it
  -- (DISC§16); any other caution closes them until the field is in order.
  local stage = reason == 'stage'
  paced.pitsClosedUntil = (variant.pits_closed and not stage) and leader.lapCount + 1 or nil
  if order[1] == 0 then paced.lead = { time = sim.currentSessionTime, progress = progress(leader) } end
  note(ac.getCar(0), 'safety_car', {
    reason = reason,
    green_lap = paced.green,
    pace_kmh = paced.kmh,
    order = order,
    stage = stage and stagesDone or nil,
    -- `lap` is the player's: the leader's is where a stage ended (DISC§4.8).
    stage_lap = leader.lapCount,
  })
  local american = lex.american()
  local head = stage and (american and string.format('Stage %d over', stagesDone) or 'Caution: stage over')
    or (american and 'Caution' or 'Safety car')
  tell(ac.getCar(0), head
    .. (paced.pitsClosedUntil and ', pits closed' or (stage and ', pits open' or ''))
    .. (paced.lead and ': lead, hold ' .. table.concat({ lex.speedText(paced.kmh) }) or ': hold your place'), 'warn',
    { said = (stage or american) and 'Caution' or 'Safety car', all = true })
  -- A lapped car that takes its lap back goes round to the back of the queue.
  if shift[0] == nil and order[1] ~= 0 and order[#order] == 0 and variant.lapped and variant.lapped ~= 'stay' then
    local free = lex.stock_car()
    tell(ac.getCar(0), free and 'Free pass: go round to the back of the field'
      or 'Lap back: go round to the back of the queue', 'warn', { said = free and 'free pass' or 'lap back' })
  end
end

-- The player past the car they follow under the safety car: the period's
-- sanction — a 10 s stop-and-go to 2001, a drive-through after (DISC§6.6) —,
-- once a neutralisation however many cars they pass; each car passed then
-- follows them. Passing a car stopped or in the pit lane is free; a pass
-- shows as the gap forward jumping from under half a lap to over it.
-- A pass on the restart lap, behind the safety car, where it disqualifies
-- (DISC§6.6).
local function restartLap()
  return paced.kind == 'safety_car' and paced.green ~= nil and queueLeader().lapCount >= paced.green - 1
end

local function watchPasses()
  for k, i in ipairs(paced.order) do
    if i == 0 and k > 1 then
      local car, followed = ac.getCar(0), ac.getCar(paced.order[k - 1])
      local gap = ahead(car.splinePosition, followed.splinePosition)
      local half = sim.trackLengthM / 2
      local free = followed.isInPitlane or followed.speedKmh < M.STOPPED_KMH
      local passed = paced.gap and paced.gap < half and gap > half and not free and canAct
      if passed and rules.restart_disqualifies and restartLap() then
        blackFlag(car, 'safety_car', 'Black flag: disqualified, passed at the restart')
      elseif passed then
        if not paced.passCalled then
          paced.passCalled = true
          if rules.safety_car_stop_and_go then
            stopAndGo(car, PERIOD_STOP_AND_GO_S, 'safety_car')
          else
            driveThrough(car, 'safety_car')
          end
        end
        paced.order[k - 1], paced.order[k] = 0, paced.order[k - 1]
        -- The car followed has changed: its gap is read afresh next frame.
        gap = nil
      end
      paced.gap = gap
      return
    end
  end
end

-- The next stage's lap and the race's laps; nil with no stage left.
local function nextStageLap()
  local share = rules.stages and rules.stages[stagesDone + 1]
  local session = ac.getSession(sim.currentSessionIndex)
  local laps = session and session.laps or 0
  if not share or laps <= 0 then return nil end
  return stageLap(share, laps), laps
end

-- The next stage, once the leader has reached its lap: that lap and the
-- race's laps; nil before it, or with no stage left.
local function stageReached()
  local lap, laps = nextStageLap()
  if not lap then return nil end
  local leader = ac.getCar(runningOrder()[1])
  if leader and leader.lapCount >= lap then return lap, laps end
  return nil
end

-- The leader over the line. At a rolling start, the first AI: the player on
-- pole running ahead does not give themself the green.
local function greenDue()
  if not paced.green then return paced.endAt ~= nil and sim.currentSessionTime >= paced.endAt end
  if paced.kind ~= 'formation' or #paced.order == 1 then
    return queueLeader().lapCount >= paced.green
  end
  for _, i in ipairs(paced.order) do
    if i ~= 0 and ac.getCar(i).lapCount >= paced.green then return true end
  end
  return false
end

local function leaderLaps()
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.racePosition == 1 then return car.lapCount end
  end
  return 0
end

-- The leader's laps run, the one under way as its share: a lap from now is
-- a whole lap, not the next crossing of the line (seen on the bench: the
-- track clear seconds after the call, the leader near the line).
local function leaderProgress()
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.racePosition == 1 then
      local share = (car.splinePosition - (lineAt() or 0)) % 1
      -- On the line itself a rounding below it reads as the whole lap.
      if share > 1 - 1e-4 then share = 0 end
      return car.lapCount + share
    end
  end
  return 0
end

-- The field is bunched behind the safety car when every car running is within
-- this of the one it follows (DISC§6.4): then the pit road may open.
local BUNCH_M = 4 * PACE_GAP_M

local function bunched()
  for k, i in ipairs(paced.order) do
    local f = followedBy(k)
    -- A car going round to take its lap back (no `shift`) is not waited for.
    if f and paced.shift[i] and M.running(ac.getCar(i)) and (queued(f) - queued(i)) * sim.trackLengthM > BUNCH_M then
      return false
    end
  end
  return true
end

-- A lap or more behind the leader in the queue.
local function lappedBy(car, leader)
  return progress(leader) - progress(car) >= 1
end

-- The pit road, for `car` (DISC§6.4, DISC§16): 'open', or why not.
-- 'closed': behind the safety car, until the leader has run a lap and the
-- field is bunched — the second lap opens it anyway. 'lapped': open, but to
-- the cars on the leader's lap first (stock car). 'stage': under green, the
-- laps before the end of a stage. Under a full course yellow that closes them
-- (endurance from 2023), 'closed' to its end, once a player already at the
-- entry as it was called has had the time to be in.
function M.pitRoad(car)
  if paced then
    if paced.kind == 'virtual' and rules.safety_car.virtual_pits_closed then
      return sim.currentSessionTime - paced.since >= VIRTUAL_BRAKE_MS and 'closed' or 'open'
    end
    if not paced.pitsClosedUntil then return 'open' end
    local leader = queueLeader()
    if not paced.pitsOpenAt and leader.lapCount >= paced.pitsClosedUntil
        and (bunched() or leader.lapCount > paced.pitsClosedUntil) then
      paced.pitsOpenAt = leader.lapCount
    end
    if not paced.pitsOpenAt then return 'closed' end
    if (rules.safety_car or {}).lapped_wait and lappedBy(car, leader) then
      for _, i in ipairs(paced.order) do
        local other = ac.getCar(i)
        if not gone(i) and not lappedBy(other, leader) and other.lapCount < paced.pitsOpenAt then return 'lapped' end
      end
    end
    return 'open'
  end
  local lap = nextStageLap()
  if rules.stage_pits_closed_laps and lap and leaderLaps() >= lap - rules.stage_pits_closed_laps then
    return 'stage'
  end
  return 'open'
end

-- What the player is told as the pit road changes (the caution's own message
-- says it closed).
local pitRoadShown = 'open'
local function announcePitRoad()
  local me = ac.getCar(0)
  local state = M.pitRoad(me)
  if state == pitRoadShown then return end
  if state == 'open' and paced then
    tell(me, 'Pits open', 'info', { said = 'pits open', all = true })
  elseif state == 'lapped' then
    tell(me, 'Pits open: lead lap first', 'info', { said = 'pits open · lead lap first', all = true })
  elseif state == 'stage' then
    tell(me, string.format('Pits closed: stage ends in %d laps', rules.stage_pits_closed_laps), 'warn',
      { said = 'pits closed', all = true })
  end
  note(me, 'pit_road', { state = state })
  pitRoadShown = state
end

-- The yellow flags out at an incident or the player's call, and in again
-- once the leader has run their lap (DISC§6.6). Said only: nothing to hold.
local function yellowFlags()
  local me = ac.getCar(0)
  if yellowUntil then
    if leaderProgress() >= yellowUntil then
      yellowUntil = nil
      note(me, 'track_clear', {})
      tell(me, 'Track clear', 'info', { said = 'track clear', all = true })
    end
  elseif incident or requested then
    yellowUntil = leaderProgress() + YELLOW_LAPS
    note(me, 'yellow_flags', { reason = incident and 'incident' or 'request', clear_lap = math.ceil(yellowUntil) })
    tell(me, 'Yellow flags: slow down, no overtaking', 'warn', { said = 'yellow flags', all = true })
  end
end

-- Behind the safety car: the marshals at work, the track clear, the last lap
-- said as it begins.
local function safetyCarOut()
  local blocked = blocking()
  if #blocked > 0 and sim.currentSessionTime - paced.since >= MARSHALS_MS then
    for _, i in ipairs(blocked) do
      if i ~= 0 then retire(ac.getCar(i), 'stopped') end
    end
  end
  -- Blocked again before the last lap is said: it stays out.
  if #blocked > 0 and not paced.lastLapSaid then paced.green = nil end
  if not paced.green and #blocked == 0 then
    paced.green = queueLeader().lapCount + CAUTION_LAPS
    note(ac.getCar(0), 'track_clear', { green_lap = paced.green })
  end
  if not paced.lastLapSaid and restartLap() then
    paced.lastLapSaid = true
    tell(ac.getCar(0), 'Safety car in this lap', 'warn', { said = 'safety car in this lap', all = true })
  end
end

-- Under the virtual one: its end said once the track is clear, the safety car
-- itself when the incident lasts.
local function virtualOut()
  local me = ac.getCar(0)
  if me.isRaceFinished then
    -- Past the flag, the player is held to nothing.
    paced.lead = nil
  elseif not paced.lead and sim.currentSessionTime - paced.since >= VIRTUAL_BRAKE_MS then
    paced.lead = { time = sim.currentSessionTime, progress = progress(me) }
  end
  local clear = #blocking() == 0
  if clear and not paced.endAt then
    paced.endAt = sim.currentSessionTime + VIRTUAL_END_MS
    tell(me, M.virtualName() .. ' ending', 'info', { said = M.virtualName():lower() .. ' ending', all = true })
  elseif not clear then
    paced.endAt = nil
    if sim.currentSessionTime - paced.since >= VIRTUAL_MS then safetyCar('incident') end
  end
end

-- Once a frame of a race under way: pace, release, or start pacing.
function M.update()
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and math.abs(lapShare(car) - 0.5) < 0.5 - NEAR_LINE then lapAway[i] = car.lapCount end
  end
  announcePitRoad()
  if paced then
    incident, requested = false, false
    -- A stage that ends under the safety car ends under it, as in the real
    -- series: no caution of its own at the restart (DISC§6.4).
    while paced.kind == 'safety_car' and stageReached() do
      stagesDone = stagesDone + 1
    end
    for i, at in pairs(paced.at or {}) do
      local now = ac.getCar(i).splinePosition
      paced.run[i], paced.at[i] = paced.run[i] + wrap(now - at), now
    end
    if paced.kind == 'safety_car' then safetyCarOut() end
    if paced.kind == 'virtual' then virtualOut() end
    if greenDue() then
      green()
    else
      holdPace()
      if paced.kind == 'safety_car' then watchPasses() end
    end
    return
  end
  if rules.rolling_start and not formationDone then return formation() end
  measure()
  local lap, laps = stageReached()
  if lap then
    stagesDone = stagesDone + 1
    if lap + CAUTION_LAPS < laps then return safetyCar('stage') end
  end
  -- Nobody to hold without physics access: no safety car then.
  if rules.safety_car and canAct and (incident or requested) then
    -- A natural caution this close to the end of a stage ends it there
    -- (DISC§16, Cup Series from August 2026): the caution is the stage break.
    local ends, total = nextStageLap()
    if incident and ends and rules.stage_ends_at_caution_laps
        and ends - leaderLaps() <= rules.stage_ends_at_caution_laps and ends + CAUTION_LAPS < total then
      stagesDone = stagesDone + 1
      return safetyCar('stage')
    end
    if incident and not requested and rules.safety_car.virtual then
      virtualSafetyCar()
    else
      safetyCar(incident and 'incident' or 'request')
    end
  end
  if rules.yellow_flags then yellowFlags() end
  incident, requested = false, false
end

-- A fault on the pit road under the caution costs the place, not a penalty
-- to serve (DISC§6.6): in the American series, behind the pace car.
function M.underCaution()
  return paced ~= nil and paced.kind == 'safety_car' and lex.american()
end

-- A pit road fault under caution costs the place, not a pass-through
-- (DISC§6.6): the player is told how many cars to let by, and the green
-- judges whether they did. Not told twice for one passage, nor with no one behind.
function M.tailOfField(car, s)
  if s.tail or not paced or paced.kind ~= 'safety_car' or not canAct then return end
  local n = carsBehind()
  if n == 0 then return end
  s.tail = true
  note(car, 'tail_of_field', { cars = n })
  tell(car, string.format('Go to the tail of the field: let %d car%s by', n, n == 1 and '' or 's'), 'bad',
    { said = 'tail of the field' })
end

-- What the pace window says of the pace `car` holds (DISC§6.5): on a formation lap
-- or behind the safety car, with the car followed (ahead) or, leading the
-- file, the one behind; nil while racing.
function M.info(car)
  -- Without physics access nobody is held nor judged: no pace to show.
  if not (paced and canAct) then return nil end
  local info = { kind = paced.kind, speed = car.speedKmh, target = paced.kmh, last = paced.lastLapSaid,
    ending = paced.endAt ~= nil, fixed = paced.kind == 'virtual' and rules.safety_car.virtual_kmh ~= nil }
  if paced.kind == 'virtual' then return info end
  local followed
  if paced.kind == 'formation' then
    followed = neighbour(car.index, -1)
    info.most = PACE_GAP_M + LEAD_MARGIN_M
    -- The line, by the AI furthest round: the first of them over it gives the green.
    local done = 0
    for _, i in ipairs(paced.order) do
      if i ~= 0 then done = math.max(done, paced.run[i] - paced.from[i]) end
    end
    if done > 0 then info.line = (1 - done) * sim.trackLengthM end
  else
    local k = placeOf(car.index)
    followed = paced.order[k] and followedBy(k)
    -- First in the queue, the pace theirs to keep (`ranAway`): not a player
    -- with every car ahead in the pit lane or stopped (seen on the bench, P8
    -- told they led).
    info.leads = k == 1
  end
  if followed then
    info.ahead, info.gap = followed, (queued(followed) - queued(car.index)) * sim.trackLengthM
  else
    local behind = neighbour(car.index, 1)
    if behind then info.behind, info.gap = behind, (queued(car.index) - queued(behind)) * sim.trackLengthM end
  end
  return info
end

-- A serious incident seen: the safety car, or the yellow flags, at the next
-- frame.
function M.incident()
  incident = true
end

-- The player's call, and whether it is still to be made: neither already
-- asked for nor out.
function M.request()
  requested = true
end

-- How the race is neutralised now: 'formation', 'safety_car', 'virtual' or
-- 'yellow'; nil under green.
function M.neutralised()
  return paced and paced.kind or yellowUntil and 'yellow' or nil
end

function M.canCallSafetyCar()
  return not paced and not requested
end

function M.canShowYellowFlags()
  return not yellowUntil and not requested
end

-- A session starts: nothing out, nothing run.
function M.reset()
  if paced then releaseAll() end
  measured, lapAway = {}, {}
  paced, formationDone, stagesDone, pitRoadShown = nil, false, 0, 'open'
  incident, requested = false, false
  yellowUntil = nil
end

-- `r`: what the referee gives, once, as its script ends: the rules and the
-- journal, a car's state, where the lap counter ticks (`line`), the start of
-- the race at the green (`raceStarts`), and the sanctions it calls.
function M.install(r)
  rules, canAct, note, tell = r.rules, r.canAct, r.note, r.tell
  stateOf, lineAt, raceStarts, wrap, ahead = r.state, r.line, r.raceStarts, r.wrap, r.ahead
  formationLaps, JUMP_M, PERIOD_STOP_AND_GO_S = r.formationLaps, r.JUMP_M, r.PERIOD_STOP_AND_GO_S
  driveThrough, stopAndGo, blackFlag, jumped = r.driveThrough, r.stopAndGo, r.blackFlag, r.jumped
  retire = r.retire
end

return M
