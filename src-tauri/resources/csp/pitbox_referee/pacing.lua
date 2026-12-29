-- Rolling start, stage ends and the safety car (DISC§6.3, DISC§6.4, DISC§4.8):
-- one mechanism. The AI are held at one pace, each car keeping its gap to the
-- one it follows, then released together when the leader crosses the line —
-- at a rolling start the first AI over it, never the player alone.
-- The player is told, not held: past the car they follow at the green of a
-- rolling start is a jump start, and so is a leader that ran away from the
-- car behind it; past the car they follow under the safety car is a pass
-- under it. Without physics access nobody is held, and nobody is judged.
--
-- The referee's script (`pitbox_referee.lua`) runs it once a frame of a race
-- and gives it what it needs (`M.install`); it keeps the state of the pacing.

local lex = require('lexicon')

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, canAct, note, tell, stateOf, lineAt, raceStarts, wrap, ahead, formationLaps
local driveThrough, stopAndGo, blackFlag, jumped
local JUMP_M, PERIOD_STOP_AND_GO_S

-- The pace, km/h, and the gap each car keeps to the one it follows, metres.
local PACE_KMH = 90
local PACE_GAP_M = 15
-- How far ahead of the car behind it a car with none to follow may be at
-- the green, metres: further, it did not wait for the field.
local LEAD_MARGIN_M = 50
-- The laps the leader runs behind the safety car before the restart: after a
-- stage end, and after an incident or the player's call.
local CAUTION_LAPS = 2
local SAFETY_CAR_LAPS = 3
local NO_LIMIT_KMH = 1000
-- Slower than this, out of the pit lane, for that long: a car stopped on the
-- track, the serious incident that calls the safety car out.
M.STOPPED_KMH = 10
M.STOPPED_MS = 10000

-- { kind = 'formation' or 'safety_car', order = car indices, files = 1 or 2,
-- green = the leader's lap count that ends it, pitsClosedUntil = the leader's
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

local function progress(car)
  return car.lapCount + (car.splinePosition - (lineAt() or 0)) % 1
end

local function setPace(i, kmh)
  if i ~= 0 and canAct and physics.setAITopSpeed then physics.setAITopSpeed(i, kmh) end
end

-- One file, or two side by side: -0.5 to the left of the line, 0.5 right.
local function setFile(i, offset)
  if i ~= 0 and canAct and physics.setAISplineOffset then physics.setAISplineOffset(i, offset, offset ~= 0) end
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
-- car ahead of the leader on the track joins the back too. Returns the order
-- and the laps each car keeps down.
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
      shift[i] = math.floor(behind)
      rel[i] = behind - shift[i]
      queue[#queue + 1] = i
    end
  end
  table.sort(queue, function(a, b) return rel[a] < rel[b] end)
  for _, i in ipairs(tail) do queue[#queue + 1] = i end
  return queue, shift
end

local function startPacing(kind, green, files, order, shift)
  paced = { kind = kind, order = order, files = files, green = green, shift = shift or {} }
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
-- still ahead on the track and, under the safety car, still running — a car
-- passed while stopped or in the pit lane is not waited for.
local function followedBy(k)
  local j = k - paced.files
  while j >= 1 do
    local f = paced.order[j]
    local ok = paced.kind ~= 'safety_car' or M.running(ac.getCar(f))
    -- A player who left their place on the formation lap is not chased.
    if f == 0 and paced.kind == 'formation' then
      ok = (queued(0) - queued(paced.order[k])) * sim.trackLengthM <= PACE_GAP_M + LEAD_MARGIN_M
    end
    if ok and queued(f) > queued(paced.order[k]) then return f end
    j = j - paced.files
  end
  return nil
end

-- Each car at the pace, faster when it lags the car it follows, slower when
-- it closes on it.
local function holdPace()
  for k, i in ipairs(paced.order) do
    local followed = followedBy(k)
    local kmh = PACE_KMH
    if followed then
      local gap = (queued(followed) - queued(i)) * sim.trackLengthM
      kmh = PACE_KMH + math.max(-30, math.min(40, (gap - PACE_GAP_M) * 0.5))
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

-- The player's place in the queue.
local function playerPlace()
  local k = 1
  while paced.order[k] and paced.order[k] ~= 0 do k = k + 1 end
  return k
end

-- The player's neighbour in their file, ahead (step -1) or behind (1), the
-- cars out of the queue skipped; nil without one.
local function neighbour(step)
  local j = playerPlace() + step * paced.files
  while paced.order[j] and gone(paced.order[j]) do j = j + step * paced.files end
  return paced.order[j]
end

-- How far the player jumped at the green, metres, 0 if they did not: past the
-- car they follow, or, leading their file, away from the car behind beyond
-- the gap and the margin. The AI, held by the app, are not judged.
local function overshoot()
  local followed = neighbour(-1)
  if followed then
    local past = (queued(0) - queued(followed)) * sim.trackLengthM
    return past > JUMP_M and past or 0
  end
  local behind = neighbour(1)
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
  local allowed = seconds * PACE_KMH / 3.6 * 1.1 + LEAD_MARGIN_M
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
  if paced.kind == 'safety_car' and paced.order[1] == 0 and canAct and ranAway() then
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
  for _, i in ipairs(paced.order) do
    setPace(i, NO_LIMIT_KMH)
    setFile(i, 0)
  end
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

-- The safety car out, for `laps` of the leader, in the ruleset's variant; a
-- stage end takes the default one when the ruleset has none.
local function safetyCar(reason, laps)
  local variant = rules.safety_car or {}
  local order, shift = queueOrder(variant.lapped)
  local leader = ac.getCar(order[1])
  startPacing('safety_car', leader.lapCount + laps, 1, order, shift)
  -- A stage break leaves the pits open: the stop is the point of it
  -- (DISC§16); any other caution closes them until the field is in order.
  local stage = reason == 'stage'
  paced.pitsClosedUntil = (variant.pits_closed and not stage) and leader.lapCount + 1 or nil
  if order[1] == 0 then paced.lead = { time = sim.currentSessionTime, progress = progress(leader) } end
  note(ac.getCar(0), 'safety_car', {
    reason = reason,
    green_lap = paced.green,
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
    .. (paced.lead and ': lead, hold ' .. table.concat({ lex.speedText(PACE_KMH) }) or ': hold your place'), 'warn',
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
  return paced.kind == 'safety_car' and ac.getCar(paced.order[1]).lapCount >= paced.green - 1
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
  if paced.kind ~= 'formation' or #paced.order == 1 then
    return ac.getCar(paced.order[1]).lapCount >= paced.green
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
-- laps before the end of a stage.
function M.pitRoad(car)
  if paced then
    if not paced.pitsClosedUntil then return 'open' end
    local leader = ac.getCar(paced.order[1])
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

-- Once a frame of a race under way: pace, release, or start pacing.
function M.update()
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
    if greenDue() then
      green()
    else
      holdPace()
      if paced.kind == 'safety_car' then watchPasses() end
    end
    return
  end
  if rules.rolling_start and not formationDone then return formation() end
  local lap, laps = stageReached()
  if lap then
    stagesDone = stagesDone + 1
    if lap + CAUTION_LAPS < laps then return safetyCar('stage', CAUTION_LAPS) end
  end
  -- Nobody to hold without physics access: no safety car then.
  if rules.safety_car and canAct and (incident or requested) then
    -- A natural caution this close to the end of a stage ends it there
    -- (DISC§16, Cup Series from August 2026): the caution is the stage break.
    local ends, total = nextStageLap()
    if incident and ends and rules.stage_ends_at_caution_laps
        and ends - leaderLaps() <= rules.stage_ends_at_caution_laps and ends + CAUTION_LAPS < total then
      stagesDone = stagesDone + 1
      return safetyCar('stage', CAUTION_LAPS)
    end
    safetyCar(incident and 'incident' or 'request', SAFETY_CAR_LAPS)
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

-- What the pace window says of the pace held (DISC§6.5): on a formation lap
-- or behind the safety car, with the car followed (ahead) or, leading the
-- file, the one behind; nil while racing.
function M.info(car)
  -- Without physics access nobody is held nor judged: no pace to show.
  if not (paced and canAct) then return nil end
  local info = { kind = paced.kind, speed = car.speedKmh, target = PACE_KMH }
  local followed
  if paced.kind == 'formation' then
    followed = neighbour(-1)
    info.most = PACE_GAP_M + LEAD_MARGIN_M
    -- The line, by the AI furthest round: the first of them over it gives the green.
    local done = 0
    for _, i in ipairs(paced.order) do
      if i ~= 0 then done = math.max(done, paced.run[i] - paced.from[i]) end
    end
    if done > 0 then info.line = (1 - done) * sim.trackLengthM end
  else
    local k = playerPlace()
    followed = paced.order[k] and followedBy(k)
    -- First in the queue, the pace theirs to keep (`ranAway`): not a player
    -- with every car ahead in the pit lane or stopped (seen on the bench, P8
    -- told they led).
    info.leads = k == 1
  end
  if followed then
    info.ahead, info.gap = followed, (queued(followed) - queued(0)) * sim.trackLengthM
  else
    local behind = neighbour(1)
    if behind then info.behind, info.gap = behind, (queued(0) - queued(behind)) * sim.trackLengthM end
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

function M.canCallSafetyCar()
  return not paced and not requested
end

function M.canShowYellowFlags()
  return not yellowUntil and not requested
end

-- A session starts: nothing out, nothing run.
function M.reset()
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
end

return M
