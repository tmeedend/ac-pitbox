-- Pit Box Referee: watches a championship session, enforces what can be
-- enforced during the race, and keeps the session's journal
-- (docs/SPEC-disciplines.md DISC§5, DISC§6).
--
-- Pit Box links this app into `apps/lua` for one session and writes a job:
-- the session, its cars and the season's sanctions. The app notes facts car
-- by car — excursions with four wheels out, contacts, pit stops, the pit
-- lane, the start — and acts on its own where the rule is plain: DRS shut
-- outside one second, fuel added put back when refuelling is banned or
-- beyond a car's allocation, a
-- drive-through called for speeding in the pit lane or a jump start, an AI
-- called in and held at its mandatory stops, a stop-and-go called for a stop
-- the rules sanction that way (served in the race, DISC§6.1), the relays of a
-- crew (DISC§6.2), the formation lap of a rolling start, and the safety car
-- after a car stopped on the track, at the player's call or at the end of
-- each stage (DISC§6.3, DISC§6.4, DISC§4.8). What
-- needs the whole race (the excursions counted, a drive-through never served,
-- the compounds) Pit Box judges on the way back, from the journal
-- (`crates/championship/src/stewarding.rs`). A sanction is imposed during the
-- race on the player's car only; an AI's drive-through is a stop requested.
-- A one-lap qualifying the player runs alone (`onelap.lua`, DISC§13.2).
--
-- Without a job file this script does nothing: it is loaded with the game
-- (`LAZY = NONE`) because nobody opens its window. With one, it opens the
-- windows the session needs itself (`windows.lua`, DISC§6.5).

local WORK = ac.getFolder(ac.FolderID.ACDocuments) .. '/pitbox_referee'
local JOB_FILE = WORK .. '/job.json'
local JOURNAL_FILE = WORK .. '/journal.json'
-- How often the journal is written while something changed, in seconds: the
-- game may be closed at any time, and what is not on disk is lost.
local SAVE_EVERY = 5
-- A car this far from its grid slot before the start has jumped it.
local JUMP_M = 0.5
-- Over the pit-lane limit by more than this is speeding: the limiter's own
-- overshoot is not.
local PIT_MARGIN_KMH = 2
-- Fuel added at a stop below this is the gauge's noise.
local REFUEL_L = 0.5
-- What Pit Box adds at the finish for a drive-through not served, and for
-- tyres changed where it is banned (`stewarding::DRIVE_THROUGH_SECONDS`):
-- said in the race, judged after it.
local DRIVE_THROUGH_S = 20
local TYRE_CHANGE_S = DRIVE_THROUGH_S
-- The period's sanctions (DISC§6.6), as `stewarding` counts them: the 1990s
-- stop-and-go, the minute a jump start cost before 1991, the 2025 pit-lane
-- scale (under 6 km/h over 5 s, up to 15 a drive-through, beyond a
-- stop-and-go), and the laps a penalty may stay unserved before the black flag.
local PERIOD_STOP_AND_GO_S = 10
local MINUTE_ADDED_S = 60
local GRADUATED_DRIVE_THROUGH_KMH = 6
local GRADUATED_STOP_AND_GO_KMH = 15
local GRADUATED_PIT_LANE_S = 5
local BLACK_FLAG_LAPS = 3
-- A jump start of this lead or more takes the heavier sanction of its scale,
-- where the period sets none (`rules.jump_heavy_m`, `stewarding::JUMP_HEAVY_M`).
local JUMP_HEAVY_M = 5
-- The track is wet from here: DRS stays shut, the compound rule is off.
local WET = 0.1
-- How far along the lap one DRS zone runs, at most: the decision taken when
-- DRS first opens in a zone holds that far.
local DRS_ZONE_SPAN = 0.15

local job = nil
do
  local raw = io.load(JOB_FILE)
  if raw then
    local ok, parsed = pcall(JSON.parse, raw)
    if ok and type(parsed) == 'table' then
      job = parsed
    else
      ac.warn('pitbox_referee: unreadable job file')
    end
  end
end

local sim = ac.getSim()
-- The windows the player reads the rules on (DISC§6.5).
local windows = require('windows')
local onelap = require('onelap')
local rules = job and job.sanctions or {}
local lex = require('lexicon')
lex.set(rules.american, rules.stock_car)
-- The game's own speed unit, Options > General: CSP's `useImperialUnits`.
lex.setUnits(function() return ac.getUI().useImperialUnits end)
-- The sanctions the player drives under (DISC§6.6): the period's, or today's
-- (`rules.modern`) under « Penalties: modern », chosen as each session starts
-- and noted, for Pit Box to judge by the same on the way back.
local PERIOD_KEYS = { 'jump_start', 'jump_heavy_m', 'track_limits', 'pit_lane_speed', 'pit_lane_penalty', 'pit_lane_fine',
  'black_flag', 'yellow_flags', 'track_gain', 'track_gain_seconds', 'cut_stop_and_go', 'safety_car_stop_and_go',
  'restart_disqualifies' }
local period = {}
for _, k in ipairs(PERIOD_KEYS) do period[k] = rules[k] end
local journal = job and {
  job = job,
  csp = ac.getPatchVersionCode(),
  physics = physics.allowed(),
  cars = sim.carsCount,
  events = {},
} or nil
local dirty = journal ~= nil
local status = job and 'watching' or 'idle'
local canAct = journal ~= nil and journal.physics

if job and not canAct then
  -- DISC§6: said on screen when physics access is refused; the journal is
  -- still kept, and Pit Box judges what it can on the way back.
  ac.setMessage('Pit Box', 'Physics access refused: the rules are noted, not enforced.', nil, 10)
end

local function save()
  if not io.save(JOURNAL_FILE, JSON.stringify(journal), true) then
    ac.warn('pitbox_referee: could not write ' .. JOURNAL_FILE)
  end
  dirty = false
end

local function note(car, kind, fields)
  local e = fields or {}
  e.kind = kind
  e.car = car.index
  e.lap = car.lapCount
  e.session = sim.currentSessionIndex
  -- Between two sessions the game's clock reads -1.8e308 (seen in a
  -- journal): a time Pit Box could not read, which lost the whole journal.
  local t = sim.currentSessionTime
  e.time_ms = (t > 0 and t < 1e12) and math.floor(t) or 0
  journal.events[#journal.events + 1] = e
  dirty = true
end

onelap.note = function(i, kind, fields) note(ac.getCar(i), kind, fields) end

local function isRace()
  return sim.raceSessionType == ac.SessionType.Race
end

local function isWet()
  return (sim.rainWetness or 0) > WET
end

local function clock(ms)
  local s = math.floor(ms / 1000)
  return string.format('%d:%02d', math.floor(s / 60), s % 60)
end

-- Said to the player only: the AI hears nothing. On the race control window,
-- and in the middle of the screen with a level ('bad', 'warn', 'good').
-- `band`, what cannot wait for the end of a TV moment (DISC§6.5): its words
-- in the broadcast's band, `{ said, all }` — `all` for a flag, everyone's.
-- The player out at the black flag, this session (DISC§6.6).
local playerOut = false
local function tell(car, text, level, band)
  if car.index ~= 0 then return end
  -- Disqualified: nothing more about the player, the whole field's news only.
  if playerOut and not (band and band.all) then return end
  windows.tell(text, level, band)
end

-- What each car was doing at the previous frame, for the current session.
local was = {}
local session = -1
local started = false
local wetNoted = false
-- The race's start, in session time — the green of a rolling start, so that
-- windows and times leave its formation lap out —, and whether the
-- mandatory-stop window has been noted closed.
local raceStart = nil
local windowClosed = false

-- Milliseconds of race since the start; nil before it.
local function sinceStart()
  return raceStart and (sim.currentSessionTime - raceStart) or nil
end

local function stateOf(i, car)
  local s = was[i]
  if not s then
    s = {
      outside = false,
      outsideSince = 0,
      excursions = 0,
      cuts = car.lapCutsCount,
      collided = car.collidedWith,
      inPit = car.isInPit,
      inPitlane = car.isInPitlane,
      pitlaneTop = 0,
      speeding = false,
      pending = 0,
      -- What each pending drive-through was called for, the first to serve
      -- first: a passage that serves one and calls another says which.
      pendingRules = {},
      -- Each penalty still to serve, `{ lap, rule }`, by kind, the first
      -- called first: three laps on, the black flag (DISC§6.6).
      pendingDue = {},
      stopAndGoDue = {},
      fuel = car.fuel,
      compound = car.compoundIndex,
      -- The compounds raced on, the start's included (DISC§6, two dry
      -- compounds), and whether tyres changed where it is banned.
      compounds = { [car.compoundIndex] = true },
      compoundCount = 1,
      tyresChanged = false,
      grid = car.splinePosition,
      jump = 0,
      drsFrom = nil,
      drsBlocked = false,
      drsLap = -1,
      laneEnteredAt = nil,
      laneClock = nil,
      boxSince = nil,
      stationary = nil,
      called = 0,
      inside = 0,
      stopsOutside = {},
      judgedOutside = 0,
      joker = true,
      stopAndGo = {},
      changed = false,
      seat = 1,
      stintStart = nil,
      driven = {},
      offered = false,
      relayCalled = false,
      finished = false,
      -- Seconds the stewards will add at the finish, said as they come.
      dueSeconds = 0,
      -- Led the race at the line, once: the lap led point (DISC§4.2).
      led = false,
      lapSeen = car.lapCount,
    }
    was[i] = s
  end
  return s
end

-- The black flag (DISC§6.6), defined with the watch on penalties left unserved.
local blackFlag

local function driveThrough(car, rule)
  local s = was[car.index]
  if s.blackFlag then return end
  s.pending = s.pending + 1
  s.pendingRules[#s.pendingRules + 1] = rule
  s.pendingDue[#s.pendingDue + 1] = { lap = car.lapCount, rule = rule }
  note(car, 'drive_through', { rule = rule })
  if not canAct then return end
  if car.index == 0 then
    physics.setCarPenalty(ac.PenaltyType.MandatoryPits, 3)
    local said = rule:gsub('_', ' ')
    tell(car, string.format('Drive-through: box within %d laps', BLACK_FLAG_LAPS), 'bad',
      { said = 'drive-through · ' .. said })
  else
    physics.setAIPitStopRequest(car.index, true)
  end
end

-- A move along the lap as a signed share of it, the short way round.
local function wrap(d)
  return (d + 0.5) % 1 - 0.5
end

-- Where the lap counter ticks on the spline, learnt at the first lap counted:
-- the spline may start elsewhere, and a car between the two read a lap out.
local line = nil

-- Metres along the lap from `from` to `to`, forward.
local function ahead(from, to)
  return ((to - from) % 1) * sim.trackLengthM
end

local function pitLimit()
  return sim.speedLimitKmh > 0 and sim.speedLimitKmh or 80
end

-- The gap to the car one place ahead, in milliseconds; nil without one.
local function gapAhead(car)
  if car.racePosition <= 1 then return nil end
  for j = 0, sim.carsCount - 1 do
    local other = ac.getCar(j)
    if other and other.racePosition == car.racePosition - 1 then
      return ahead(car.splinePosition, other.splinePosition) / math.max(car.speedKmh / 3.6, 1) * 1000
    end
  end
  return nil
end

local function drsAllowed(car)
  local drs = rules.drs
  if not isRace() or isWet() or car.lapCount + 1 < drs.from_lap then return false end
  local gap = gapAhead(car)
  return gap ~= nil and gap <= drs.gap_ms
end

-- DRS (DISC§6): decided when it first opens in a zone, held through the zone.
local function watchDrs(i, car, s)
  if s.drsFrom and ahead(s.drsFrom, car.splinePosition) > DRS_ZONE_SPAN * sim.trackLengthM then
    if s.drsBlocked then physics.allowCarDRS(i, false) end
    s.drsFrom, s.drsBlocked = nil, false
  end
  if car.drsActive and not s.drsFrom then
    s.drsFrom = car.splinePosition
    s.drsBlocked = not drsAllowed(car)
  end
  if s.drsBlocked and car.drsActive then
    physics.allowCarDRS(i, true)
    physics.setCarDRS(i, false)
    if s.drsLap ~= car.lapCount then
      note(car, 'drs_open', {})
      s.drsLap = car.lapCount
    end
  end
end

-- The mandatory stops (DISC§6.1). Pit Box judges them on the way back
-- (`judge_stops` of stewarding.rs); the app judges them the same way during
-- the race only to call the stop-and-go, which is served in the race. The
-- stops that count are the first `count` begun in the window, then the
-- earliest others; the first one short by a second or less takes the lighter
-- sanction, once.
local STOP_TOLERANCE_MS = 1000

local function minOf(i)
  local stop = rules.mandatory_stop
  local by = stop.min_ms_by_car
  return (by and by[i + 1]) or stop.min_ms
end

-- As `stewarding::FORMATION_LAPS`: the game counts the formation lap of a
-- rolling start (DISC§6.3), which no share of the distance includes.
local FORMATION_LAPS = 1
local function formationLaps()
  return rules.rolling_start and FORMATION_LAPS or 0
end

-- A car's progress in the race, in permille of its racing laps (DISC§6.1);
-- nil in a race run on time.
local function permilleOf(car)
  local laps = (ac.getSession(sim.currentSessionIndex).laps or 0) - formationLaps()
  if laps <= 0 then return nil end
  return math.floor(1000 * math.max(0, car.lapCount - formationLaps()) / laps)
end

local function byDistance(stop)
  return stop.from_percent and stop.to_percent
end

-- Where a car stands against the window, and the window, in one unit: race
-- time, or permille of the distance.
local function windowAt(stop, car)
  if byDistance(stop) then return permilleOf(car), stop.from_percent * 10, stop.to_percent * 10 end
  return sinceStart(), stop.from_ms, stop.to_ms
end

-- The window closes on the leader: by time for all at once, by distance
-- when the car furthest on passes its end.
local function windowOver(stop)
  -- At the latest when the leader finishes: no stop can be made after it.
  for i = 0, sim.carsCount - 1 do
    if ac.getCar(i).isRaceFinished then return true end
  end
  if not byDistance(stop) then return (sinceStart() or 0) >= stop.to_ms end
  local lead = 0
  for i = 0, sim.carsCount - 1 do
    lead = math.max(lead, permilleOf(ac.getCar(i)) or 0)
  end
  return lead >= stop.to_percent * 10
end

-- The kilometres of each tyre, to count those changed at a stop: a new tyre
-- starts again from nothing. Nil when the game does not say.
local function tyreKms(car)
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
  local after = before and tyreKms(car)
  if not after then return nil end
  local n = 0
  for k = 0, 3 do
    if after[k] < before[k] then n = n + 1 end
  end
  return n
end

-- `rule`: what called it; absent, the mandatory stop.
local function stopAndGo(car, seconds, rule)
  local s = was[car.index]
  if s.blackFlag then return end
  s.stopAndGo[#s.stopAndGo + 1] = seconds
  s.stopAndGoDue[#s.stopAndGoDue + 1] = { lap = car.lapCount, rule = rule or 'mandatory_stop' }
  note(car, 'stop_and_go', { seconds = seconds, rule = rule })
  if not canAct then return end
  if car.index == 0 then
    physics.setCarPenalty(ac.PenaltyType.MandatoryPits, 3)
    local said = rule and (' · ' .. rule:gsub('_', ' ')) or ''
    tell(car, string.format('Stop-go %d s: box within %d laps', seconds, BLACK_FLAG_LAPS), 'bad',
      { said = seconds .. ' s stop-go' .. said })
  else
    physics.setAIPitStopRequest(car.index, true)
  end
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
    local s = was[car.index]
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

-- A car's crew of two or more (DISC§6.2); nil for a driver alone.
local function crewOf(i)
  local c = rules.crews and rules.crews[i + 1]
  return c and #c > 1 and c or nil
end

-- A stop measured through the pit lane (DISC§6.1): how long the car stood at
-- its box, an AI held there for the stop-and-go it owes or, under `stop`,
-- the mandatory stop's minimum. A stop long enough serves the first
-- stop-and-go waiting; any other is returned, measured, as the car leaves
-- the pit lane. `t`: the race time.
local function measureStop(i, car, s, stop, t)
  if car.isInPitlane and not s.inPitlane then
    s.laneEnteredAt, s.laneClock, s.stationary, s.changed = t, sim.currentSessionTime, nil, false
    s.laneDistance, s.laneTyres = permilleOf(car), tyreKms(car)
  end
  if car.isInPit and not s.inPit then
    s.boxSince = sim.currentSessionTime
    if car.index ~= 0 and canAct then
      local hold = s.stopAndGo[1]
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
    if s.stopAndGo[1] and made.stationary_ms >= s.stopAndGo[1] * 1000 then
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

local function watchStop(i, car, s)
  local stop = rules.mandatory_stop
  local count = stop.count or 1
  local t = sinceStart()
  if not t then return end
  -- Stop k is called at its share of the window: the player told, an AI
  -- called in if it has not made it yet.
  local at, from, to = windowAt(stop, car)
  if at and s.called < count and at >= from + s.called * (to - from) / count then
    s.called = s.called + 1
    if car.index == 0 then
      if s.called == 1 then
        tell(car, string.format('Mandatory stop: window open, %d stop(s)', count))
      end
    elseif canAct and s.inside < s.called then
      physics.setAIPitStopRequest(i, true)
    end
  end
  local made = measureStop(i, car, s, stop, t)
  if made then
    note(car, 'stop', made)
    -- Too few tyres changed: not a mandatory stop. Uncounted, it counts.
    if made.tyres_changed and made.tyres_changed < (stop.min_tyres or 0) then
      tell(car, string.format('Mandatory stop: %d tyres to change, not counted', stop.min_tyres), 'warn')
      return
    end
    -- As `stewarding::judge`: where the rule wants a driver change, a crew's
    -- stop without one is no mandatory stop (seen on the bench: counted 1/2).
    if stop.driver_change and crewOf(car.index) and not made.driver_changed then
      tell(car, 'Mandatory stop: no driver change, not counted', 'warn')
      return
    end
    local inside
    if byDistance(stop) then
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

-- The relays of a crew (DISC§6.2). AC changes no driver offline: at each
-- stop an AI takes the level of the teammate with the most driving time to
-- make up (its name stays the car's: CSP renames the player only). The
-- player is offered to hand over at the stop: the car goes on under the
-- teammate's name on autopilot, and the player takes the wheel back at a
-- later stop. Each stint is noted at the stop that ends it, and at the
-- finish: Pit Box judges the driving times on the way back.
local handOver = ac.ControlButton('Pit Box/Hand over', { keyboard = { key = ui.KeyIndex.H, ctrl = true } })
local driving = rules.driving
-- A lap and a half before a limit, the car is called in.
local CALL_LAPS = 1.5

-- Each car's own name and level, read the first time it is seen: a session
-- that renamed the player must not leave its name behind.
local own = {}
local function ownOf(i, car)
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
local function nextSeat(crew, s)
  local best = nil
  for k = 1, #crew do
    if k ~= s.seat and (not best or (s.driven[k] or 0) < (s.driven[best] or 0)) then best = k end
  end
  return best
end

local function seatName(crew, i, k)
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
    physics.setDriverName(seatName(crew, i, k))
    tell(car, mine and 'You have the wheel' or ('Handed over to ' .. seatName(crew, i, k)))
  else
    local level = seatLevel(crew, i, k)
    if level and level >= 0 then physics.setAILevel(i, level) end
  end
end

-- How long the current stint may still run, in milliseconds; nil: no limit.
local function stintLeft(s)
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

local function watchRelay(i, car, s, crew)
  -- The first stint starts with the race: at the green of a rolling start,
  -- the formation lap driven by nobody's clock (seen on the bench: a stint
  -- all but used up at the green).
  if not s.stintStart then
    s.stintStart = raceStart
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
  local left = stintLeft(s)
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
    if i ~= 0 and canAct then takeSeat(i, car, s, crew, nextSeat(crew, s)) end
  end
  -- The player's car at its stop: hand over, or take the wheel back.
  if i == 0 and car.isInPit and canAct then
    local target = s.seat == 1 and nextSeat(crew, s) or 1
    if not s.offered then
      s.offered = true
      -- An obligation: missed, the stop serves no relay.
      tell(car, s.seat == 1 and ('Ctrl+H: hand over to ' .. seatName(crew, i, target)) or 'Ctrl+H: take the wheel',
        'warn')
    end
    if handOver:pressed() then takeSeat(i, car, s, crew, target) end
  end
end

-- The fuel allocation (DISC§12.3): the fuel a car may take for the whole
-- race, its start fuel included, and refuels at most. Fuel beyond it is not
-- added — put back on the way out, as the team had none left —, the player
-- sees what is left, an AI asks for no more than that.
local function allocationOf(i)
  local all = rules.fuel
  local c = all and all[i + 1]
  if type(c) ~= 'table' then return nil end
  local session = ac.getSession(sim.currentSessionIndex)
  local km = session and session.laps and session.laps > 0 and session.laps * sim.trackLengthM / 1000 or nil
  local litres = c.litres or (c.per_km and km and c.per_km * km)
  if not litres then return nil end
  local refuels = c.refuels_per_km and km and math.max(1, math.floor(c.refuels_per_km * km + 0.5)) or nil
  return { left = litres, refuels = refuels }
end

-- An AI asks, at its next stop, for no more than its allocation leaves it:
-- the fuel it has plus what is left, nothing once the refuels are spent.
local function holdAI(i, a, fuel)
  if i == 0 or not canAct or not physics.overrideAIRequestedFuel then return end
  -- 0 once spent: nothing to ask, whether the value is an amount or a level.
  local spent = a.left <= REFUEL_L or (a.refuels and a.refuels <= 0)
  physics.overrideAIRequestedFuel(i, spent and 0 or fuel + a.left)
end

local function tellFuel(car, a)
  local text = string.format('Fuel allocation: %.0f L left', math.max(0, a.left))
  if a.refuels then text = text .. string.format(', %d refuel(s)', a.refuels) end
  tell(car, text)
end

-- At the start: the start fuel counts, anything above the allocation off.
local function startFuel(i, car, s)
  local a = allocationOf(i)
  s.allocation = a
  if not a then return end
  if car.fuel > a.left and canAct then
    physics.setCarFuel(i, a.left)
    tell(car, 'Fuel allocation: start fuel cut to the allocation', 'warn')
  end
  local fuel = math.min(car.fuel, a.left)
  a.left = a.left - fuel
  note(car, 'fuel_allocation', { left = a.left, refuels = a.refuels })
  holdAI(i, a, fuel)
  tellFuel(car, a)
end

-- On the way out of the box: the fuel taken counted, what goes beyond the
-- allocation or the refuels put back. Returns the fuel the car leaves with.
local function holdFuel(i, car, s)
  local a = s.allocation
  local added = car.fuel - s.fuel
  if not a or added <= REFUEL_L then return car.fuel end
  local allowed = added
  if a.refuels then
    if a.refuels <= 0 then allowed = 0 else a.refuels = a.refuels - 1 end
  end
  allowed = math.min(allowed, math.max(0, a.left))
  a.left = a.left - allowed
  if allowed < added and canAct then
    physics.setCarFuel(i, s.fuel + allowed)
    tell(car, allowed > 0 and 'Fuel allocation: refuel stopped at the allocation' or 'Fuel allocation: no refuel left',
      'warn')
  end
  holdAI(i, a, s.fuel + allowed)
  tellFuel(car, a)
  return s.fuel + allowed
end

-- Qualifying by driver (DISC§11.3): in each qualifying session, the driver
-- of that rank in each crew drives — an AI at its level; in the player's car
-- the player, under a human teammate's name, or an AI teammate on autopilot,
-- or nobody when its time is simulated (Pit Box sets it on the way back).
-- A class may impose its qualifier (DISC§12.2): `drivers` names each car's,
-- 0-based, -1 when the rank decides. Every other session starts with each
-- car's own driver.
local function seatForSession(i, car, s)
  local crew = crewOf(i)
  if not crew or not canAct then return end
  local q = rules.qualifying
  local index = q and q.index_by_session[sim.currentSessionIndex + 1]
  local imposed = index and q.drivers and q.drivers[i + 1]
  local seat = (imposed and imposed >= 0) and imposed + 1 or index and (index % #crew) + 1 or 1
  s.seat = seat
  local name = seatName(crew, i, seat)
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

-- A jump start (DISC§6): its sanction called, or the player told the time
-- it will cost at the finish — graduated by the lead taken, as
-- `stewarding::jump_start_seconds` counts it, the longest jump only.
local function jumped(car, distance)
  note(car, 'jump_start', { distance_m = distance })
  if rules.jump_start == 'drive_through' then
    driveThrough(car, 'jump_start')
  elseif rules.jump_start == 'drive_through_or_stop_and_go' then
    if distance < (rules.jump_heavy_m or JUMP_HEAVY_M) then
      driveThrough(car, 'jump_start')
    else
      stopAndGo(car, PERIOD_STOP_AND_GO_S, 'jump_start')
    end
  elseif rules.jump_start == 'graduated' and distance >= (rules.jump_heavy_m or JUMP_HEAVY_M) then
    driveThrough(car, 'jump_start')
  elseif rules.jump_start == 'graduated' then
    local s = was[car.index]
    s.jumpSeconds = math.max(s.jumpSeconds or 0, distance < 2 and 5 or 10)
    tell(car, string.format('Jump start: +%d s at the finish', s.jumpSeconds), 'bad',
      { said = string.format('+%d s jump start', s.jumpSeconds) })
  elseif rules.jump_start == 'minute_added' then
    was[car.index].jumpSeconds = MINUTE_ADDED_S
    tell(car, 'Jump start: +1 min at the finish', 'bad', { said = '+1 min jump start' })
  elseif rules.jump_start == 'stop_and_go' then
    stopAndGo(car, PERIOD_STOP_AND_GO_S, 'jump_start')
  else
    tell(car, 'Jump start: time added at the finish', 'bad', { said = 'jump start' })
  end
end

-- The tyre rules (DISC§6), judged by Pit Box after the race from the
-- compounds the journal notes: said to the player in the race, so that the
-- sanction never comes as a surprise. A race noted wet runs free of the
-- compound rule, as `stewarding` judges it.
local function compoundsOwed(s)
  return rules.two_dry_compounds and not wetNoted and s.compoundCount < 2
end

local function tyresAtEntry(car, s)
  if rules.tyre_change_banned and not s.tyresChanged then
    tell(car, string.format('No tyre changes: a change costs +%d s at the finish', TYRE_CHANGE_S), 'warn')
  end
  if compoundsOwed(s) then tell(car, 'Two dry compounds: fit the other one', 'warn') end
end

local function tyresAtExit(car, s)
  local owed = compoundsOwed(s)
  if not s.compounds[car.compoundIndex] then
    s.compounds[car.compoundIndex] = true
    s.compoundCount = s.compoundCount + 1
  end
  if owed and not compoundsOwed(s) then tell(car, 'Two dry compounds: done', 'good') end
  if rules.tyre_change_banned and car.compoundIndex ~= s.compound and not s.tyresChanged then
    s.tyresChanged = true
    s.dueSeconds = s.dueSeconds + TYRE_CHANGE_S
    tell(car, string.format('Tyres changed: +%d s at the finish', TYRE_CHANGE_S), 'bad',
      { said = string.format('+%d s tyre change', TYRE_CHANGE_S) })
  end
end

-- Rolling start, stage ends and the safety car (DISC§6.3, DISC§6.4, DISC§4.8):
-- one mechanism. The AI are held at one pace, each car keeping its gap to the
-- one it follows, then released together when the leader crosses the line —
-- at a rolling start the first AI over it, never the player alone.
-- The player is told, not held: past the car they follow at the green of a
-- rolling start is a jump start, and so is a leader that ran away from the
-- car behind it; past the car they follow under the safety car is a pass
-- under it. Without physics access nobody is held, and nobody is judged.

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
local STOPPED_KMH = 10
local STOPPED_MS = 10000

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
  return car.lapCount + (car.splinePosition - (line or 0)) % 1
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
local function running(car)
  return not car.isInPitlane and car.speedKmh >= STOPPED_KMH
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
    if running(ac.getCar(i)) then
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
    local ok = paced.kind ~= 'safety_car' or running(ac.getCar(f))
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
  local s = was[i]
  return ac.getCar(i).isInPitlane
    or s ~= nil and s.stoppedSince ~= nil and sim.currentSessionTime - s.stoppedSince >= STOPPED_MS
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
    if i ~= 0 and running(ac.getCar(i)) and gap > 0 and gap < 1 then n = n + 1 end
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
  local me = was[0]
  if me and me.tail then
    me.tail = nil
    if canAct and not ac.getCar(0).isInPitlane and carsBehind() > 0 then driveThrough(ac.getCar(0), 'tail_of_field') end
  end
  for _, i in ipairs(paced.order) do
    setPace(i, NO_LIMIT_KMH)
    setFile(i, 0)
  end
  if paced.kind == 'formation' then raceStart = sim.currentSessionTime end
  note(ac.getCar(0), 'green', {})
  tell(ac.getCar(0), 'Green flag', 'info', { said = 'green flag', all = true })
  paced = nil
end

local function formation()
  formationDone = true
  startPacing('formation', FORMATION_LAPS, 2, runningOrder())
  note(ac.getCar(0), 'formation', { green_lap = FORMATION_LAPS })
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
      local free = followed.isInPitlane or followed.speedKmh < STOPPED_KMH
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
      local share = (car.splinePosition - (line or 0)) % 1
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
    if f and paced.shift[i] and running(ac.getCar(i)) and (queued(f) - queued(i)) * sim.trackLengthM > BUNCH_M then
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
local function pitRoad(car)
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
  local state = pitRoad(me)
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
local function pace()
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

-- The start: a car that left its slot before it, and its compound. A
-- rolling start judges the jump on the line instead (`green`).
local function watchStart(i, car, s)
  if not sim.isSessionStarted then
    s.jump = math.max(s.jump, math.min(ahead(s.grid, car.splinePosition), ahead(car.splinePosition, s.grid)))
  elseif not started then
    note(car, 'race_start', { compound = car.compoundIndex })
    s.compounds, s.compoundCount = { [car.compoundIndex] = true }, 1
    if rules.fuel then startFuel(i, car, s) end
    if rules.jump_start and not rules.rolling_start and s.jump > JUMP_M then jumped(car, s.jump) end
  end
end

-- A place gained off the track (DISC§6.6): a car passed while out, to let by
-- again within a lap of rejoining. Kept, it costs its own time where
-- excursions are counted (`track_gain_seconds`), the excursion still counted
-- besides; else the period's sanction, the jump start's. A car passed that
-- was entering the pit lane, stopped or out of the race is no place gained.
local function placeKept(car)
  note(car, 'place_kept', {})
  local seconds = rules.track_gain_seconds
  if seconds then
    was[car.index].dueSeconds = was[car.index].dueSeconds + seconds
    tell(car, string.format('Place not given back: +%d s', seconds), 'bad',
      { said = string.format('+%d s · place not given back', seconds) })
  elseif rules.jump_start == 'minute_added' then
    was[car.index].dueSeconds = was[car.index].dueSeconds + MINUTE_ADDED_S
    tell(car, 'Place not given back: +1 min at the finish', 'bad', { said = '+1 min · place not given back' })
  elseif rules.jump_start == 'stop_and_go' then
    stopAndGo(car, PERIOD_STOP_AND_GO_S, 'track_limits')
  else
    driveThrough(car, 'track_limits')
  end
end

-- The cars ahead of `car`, by index.
local function carsAhead(car)
  local ahead = {}
  for i = 0, sim.carsCount - 1 do
    local other = ac.getCar(i)
    if other and other.isConnected and i ~= car.index and other.racePosition < car.racePosition then ahead[i] = true end
  end
  return ahead
end

-- Of the cars ahead when `car` left the track, those it is now ahead of,
-- still racing: neither in the pit lane, stopped (a car out of the race
-- stops) nor finished.
local function passedOff(car, ahead)
  local passed = {}
  for i in pairs(ahead or {}) do
    local other = ac.getCar(i)
    if other and other.isConnected and running(other) and not other.isRaceFinished
      and other.racePosition > car.racePosition then
      passed[#passed + 1] = i
    end
  end
  return passed
end

local function watchPlaceGained(car, s)
  local owed = s.placeOwed
  if not owed then return end
  if #passedOff(car, owed.cars) == 0 then
    s.placeOwed = nil
    tell(car, 'Place given back', 'info')
  elseif car.lapCount > owed.lap and car.splinePosition >= owed.at or car.lapCount > owed.lap + 1 then
    s.placeOwed = nil
    placeKept(car)
  end
end

-- Four wheels out: one excursion from the moment they leave to the moment
-- one comes back, with its length; the player told where they stand.
local function watchExcursion(car, s, race)
  local out = car.wheelsOutside >= 4
  local gain = race and rules.track_gain and sim.isSessionStarted
  if gain then watchPlaceGained(car, s) end
  if out and not s.outside then
    s.outsideSince = sim.currentSessionTime
    s.aheadLeft = gain and carsAhead(car) or nil
    s.cutCalled = false
  elseif not out and s.outside then
    note(car, 'off_track', { length_ms = math.floor(sim.currentSessionTime - s.outsideSince) })
    local passed = gain and not s.placeOwed and passedOff(car, s.aheadLeft) or {}
    if #passed > 0 then
      local cars = {}
      for _, i in ipairs(passed) do cars[i] = true end
      s.placeOwed = { cars = cars, lap = car.lapCount, at = car.splinePosition }
      tell(car, 'Track limits: place gained, give it back', 'warn', { said = 'give the place back' })
    end
    local limits = rules.track_limits
    -- shortcut: a cut the game counts only after the car is back is
    -- punished twice; upgrade if seen in game.
    if race and limits and not s.cutCalled then
      s.excursions = s.excursions + 1
      if s.excursions <= limits.warnings then
        tell(car, string.format('Track limits: warning %d of %d', s.excursions, limits.warnings), 'warn')
      else
        s.dueSeconds = s.dueSeconds + limits.seconds
        tell(car, string.format('Track limits: +%d s', limits.seconds), 'bad',
          { said = string.format('+%d s track limits', limits.seconds) })
      end
    end
  end
  s.outside = out
  return out
end

-- A lap led: first at the line once the race is under way. The player's
-- pass by the pits shows the pit board.
local function watchLap(i, car, s, race, out)
  if car.lapCount ~= s.lapSeen then
    local at = wrap(car.splinePosition)
    -- Near the spline's start only: a counter that moved elsewhere is no line.
    if not line and car.lapCount == s.lapSeen + 1 and math.abs(at) < 0.15 then line = at end
    if race and sim.isSessionStarted and car.lapCount > formationLaps() and car.racePosition == 1 then s.led = true end
    s.lapSeen = car.lapCount
  end
  if i == 0 then windows.passed(car) end

  -- A qualifying lap lost (DISC§6.5): said at the off, not at the line —
  -- the game's own cut counter, or four wheels out without it; the lap out
  -- of the pits never counted anyway.
  if not race and i == 0 then
    local session = job.sessions and job.sessions[sim.currentSessionIndex + 1]
    if car.isInPitlane then s.outLapOf = car.lapCount end
    -- The game alone judges a qualifying lap (DISC§6.6): Pit Box only says it.
    local cut = car.physicsAvailable and car.lapCutsCount > s.cuts or not car.physicsAvailable and out
    -- The one lap: only its flying lap is lost, laps after it count for
    -- nothing anyway.
    local counts = session and session[1]:find('qualifying')
    if counts and session[1] == 'one_lap_qualifying' then counts = cut and onelap.cut() end
    if cut and counts and s.outLapOf ~= car.lapCount and s.invalidLap ~= car.lapCount then
      s.invalidLap = car.lapCount
      tell(car, 'Lap invalid: no time this lap', 'warn')
    end
  end
end

-- What the car does on the track: its cuts, its contacts, a stop that calls
-- the safety car out.
local function watchTrack(car, s, race)
  -- The game's own cut counter, to compare with the excursions above.
  if car.physicsAvailable then
    if car.lapCutsCount > s.cuts then
      note(car, 'cut', { count = car.lapCutsCount })
      -- A chicane cut in the race, where it is punished (DISC§6.6); the
      -- excursion it is part of not counted besides (`watchExcursion`).
      if race and rules.cut_stop_and_go and sim.isSessionStarted then
        s.cutCalled = true
        stopAndGo(car, PERIOD_STOP_AND_GO_S, 'track_limits')
      end
    end
    s.cuts = car.lapCutsCount
  end

  -- A contact starts when the car touches something it was not touching;
  -- `with` is the other car, absent for the track.
  if car.collidedWith ~= -1 and s.collided == -1 then
    note(car, 'contact', {
      with = car.collidedWith > 0 and car.collidedWith - 1 or nil,
      depth = car.collisionDepth,
      speed_kmh = car.speedKmh,
    })
  end
  s.collided = car.collidedWith

  -- A car stopped on the track, once the race is under way: the serious
  -- incident that calls the safety car out (DISC§6.4). Noted once per stop.
  if race and sim.isSessionStarted and not car.isInPitlane and not car.isRaceFinished
    and car.speedKmh < STOPPED_KMH then
    s.stoppedSince = s.stoppedSince or sim.currentSessionTime
    if (rules.safety_car or rules.yellow_flags) and not s.stoppedNoted
      and sim.currentSessionTime - s.stoppedSince >= STOPPED_MS then
      s.stoppedNoted = true
      incident = true
      note(car, 'stopped', {})
    end
  else
    s.stoppedSince, s.stoppedNoted = nil, false
  end
end

-- A pit stop: what the car had when it stopped, and when it left. Fuel
-- added where refuelling is banned, or beyond the allocation, is put back.
local function watchPitStop(i, car, s, race)
  if car.isInPit and not s.inPit then
    s.fuel, s.compound = car.fuel, car.compoundIndex
  elseif s.inPit and not car.isInPit then
    local reverted = false
    -- Read before any correction: the game may show the fuel set at once.
    local taken = car.fuel
    local after = taken
    if race and rules.refuelling_banned and canAct and taken - s.fuel > REFUEL_L then
      physics.setCarFuel(i, s.fuel)
      reverted = true
      tell(car, 'Refuelling is banned: fuel put back', 'warn')
    elseif race and s.allocation then
      -- What the car keeps: a refuel cut short still refuelled.
      after = holdFuel(i, car, s)
      reverted = after - s.fuel <= REFUEL_L and taken - s.fuel > REFUEL_L
    end
    note(car, 'pit_stop', {
      fuel_before = s.fuel,
      fuel_after = after,
      compound_before = s.compound,
      compound_after = car.compoundIndex,
      reverted = reverted,
    })
    if race then tyresAtExit(car, s) end
  end
  s.inPit = car.isInPit
end

-- The pit lane: its top speed, noted on the way out. Speeding calls a
-- drive-through, served by the next passage; any passage serves one
-- called before it.
-- What speeding in the pit lane costs in the race (DISC§6.6), by the
-- period: a drive-through, a stop-and-go, or the 2025 scale by the excess.
local PIT_PENALTY_SAID = { stop_and_go = 'stop-go 10 s', graduated = 'penalty' }
-- What speeding in the pit lane costs this session, as the alert and the
-- pace window both say it: the period's penalty in the race, its fine
-- outside; nil where nothing is judged.
-- A fault on the pit road under the caution costs the place, not a penalty
-- to serve (DISC§6.6): in the American series, behind the pace car.
local function underCaution()
  return paced ~= nil and paced.kind == 'safety_car' and lex.american()
end

local function pitPenaltyWord()
  if isRace() then
    if underCaution() then return rules.pit_lane_speed and 'tail of the field' or nil end
    return rules.pit_lane_speed and (PIT_PENALTY_SAID[rules.pit_lane_penalty] or 'drive-through') or nil
  end
  return rules.pit_lane_fine and 'fine' or nil
end
local function pitLanePenalty(car, s, over)
  local kind = rules.pit_lane_penalty
  if kind == 'stop_and_go' or kind == 'graduated' and over > GRADUATED_STOP_AND_GO_KMH then
    stopAndGo(car, PERIOD_STOP_AND_GO_S, 'pit_lane_speed')
  elseif kind == 'graduated' and over < GRADUATED_DRIVE_THROUGH_KMH then
    s.dueSeconds = s.dueSeconds + GRADUATED_PIT_LANE_S
    tell(car, string.format('Pit lane speeding: +%d s', GRADUATED_PIT_LANE_S), 'bad',
      { said = string.format('+%d s pit speeding', GRADUATED_PIT_LANE_S) })
  else
    driveThrough(car, 'pit_lane_speed')
  end
end

-- In practice and qualifying, a fine (DISC§6.6): said in race control, of
-- no effect on the classification, its amount only where it is sourced.
local function pitLaneFine(car, over)
  local f = rules.pit_lane_fine
  local amount = f.per_kmh and math.ceil(over) * f.per_kmh
  if amount and f.max then amount = math.min(amount, f.max) end
  tell(car, amount and string.format('Pit lane speeding: €%d fine', amount) or 'Pit lane speeding: fine')
end

-- A pit road fault under caution costs the place, not a pass-through
-- (DISC§6.6): the player is told how many cars to let by, and the green
-- judges whether they did. Not told twice for one passage, nor with no one behind.
local function tailOfField(car, s)
  if s.tail or not paced or paced.kind ~= 'safety_car' or not canAct then return end
  local n = carsBehind()
  if n == 0 then return end
  s.tail = true
  note(car, 'tail_of_field', { cars = n })
  tell(car, string.format('Go to the tail of the field: let %d car%s by', n, n == 1 and '' or 's'), 'bad',
    { said = 'tail of the field' })
end

local PIT_ROAD_CLOSED = {
  closed = 'Pits closed under the safety car',
  lapped = 'Pits closed to lapped cars: lead lap first',
  stage = 'Pits closed: stage ending',
}
local function watchPitLane(i, car, s, race)
  -- Pits closed: the player only, the AI do not know, and the app itself
  -- calls them in.
  if i == 0 and car.isInPitlane and not s.inPitlane and race then
    local state = pitRoad(car)
    if state ~= 'open' then
      -- Under green a pass-through; behind the safety car, as it was.
      s.enteredClosed = state == 'stage' and 'pit_lane_closed' or (lex.american() and 'tail_of_field' or 'safety_car')
      tell(car, PIT_ROAD_CLOSED[state], 'bad', { said = 'pits closed' })
    end
  end
  -- What was owed on the way in: a penalty called while already in the lane
  -- is served by a later passage, not by this one.
  if car.isInPitlane and not s.inPitlane then s.owed = s.pending end
  if car.isInPitlane then
    s.pitlaneTop = math.max(s.pitlaneTop, car.speedKmh)
    if car.speedKmh > pitLimit() + PIT_MARGIN_KMH then
      -- Said as it happens; the drive-through itself is called on the way out.
      if not s.speeding and race and rules.pit_lane_speed and canAct then
        local what = pitPenaltyWord()
        tell(car, 'Speeding in the pit lane: ' .. what, 'bad', { said = what .. ' · pit speeding' })
      end
      s.speeding = true
    end
  elseif s.inPitlane then
    note(car, 'pit_lane', { top_kmh = s.pitlaneTop })
    if s.pending > 0 and (s.owed or 0) > 0 then
      s.pending = s.pending - 1
      local rule = table.remove(s.pendingRules, 1)
      table.remove(s.pendingDue, 1)
      note(car, 'drive_through_served', {})
      tell(car, rule and ('Drive-through served: ' .. rule:gsub('_', ' ')) or 'Drive-through served', 'good')
    end
    if s.speeding and rules.pit_lane_speed then
      local over = s.pitlaneTop - pitLimit()
      note(car, 'speeding', { over_kmh = over })
      if race and underCaution() then
        s.enteredClosed = 'tail_of_field' -- under caution: the tail of the field, not a pass-through
      elseif race then
        pitLanePenalty(car, s, over)
      elseif rules.pit_lane_fine then
        pitLaneFine(car, over)
      end
    end
    -- Called on the way out, so that this passage does not serve it.
    if s.enteredClosed == 'tail_of_field' then
      if i == 0 then tailOfField(car, s) end
    elseif s.enteredClosed then
      driveThrough(car, s.enteredClosed)
    end
    s.enteredClosed = nil
    s.pitlaneTop, s.speeding = 0, false
  end
  s.inPitlane = car.isInPitlane
end

-- A penalty left unserved three laps after its call (DISC§6.6): out of the
-- race at the black flag, the car sent back to its box and kept there until
-- the session ends (`parked`, let go at the next one).
local parked = {}
-- `rule`: what disqualifies; `text`: what the player reads.
function blackFlag(car, rule, text)
  local s = was[car.index]
  if s.blackFlag then return end
  s.blackFlag = rule
  note(car, 'black_flag', { rule = rule })
  tell(car, text, 'bad', { said = 'black flag · ' .. rule:gsub('_', ' ') })
  if car.index == 0 then playerOut = true end
  if not canAct then return end
  physics.teleportCarTo(car.index, ac.SpawnSet.Pits)
  if car.index == 0 then physics.setCarNoInput(true) else physics.setAINoInput(car.index, true) end
  parked[#parked + 1] = car.index
end

-- What called a penalty, as the call says it.
local REASON_SAID = {
  pit_lane_speed = 'pit lane speeding',
  pit_lane_closed = 'pit lane closed',
  safety_car = 'safety car breach',
  jump_start = 'jump start',
  track_limits = 'track limits',
  mandatory_stop = 'mandatory stop',
}

-- The penalty to serve first, with its reason and the laps left before the
-- black flag: « Drive-through: pit lane speeding, within 3 laps »; nil
-- with none.
local function dueText(car)
  local s = was[car.index]
  local due, kind = s.pendingDue[1], 'Drive-through'
  local sg = s.stopAndGoDue[1]
  if sg and (not due or sg.lap < due.lap) then due, kind = sg, string.format('Stop-and-go %d s', s.stopAndGo[1]) end
  if not due then return nil end
  local left = math.max(1, due.lap + BLACK_FLAG_LAPS - car.lapCount)
  local why = REASON_SAID[due.rule] or (due.rule:gsub('_', ' '))
  return string.format('%s: %s, within %d lap%s', kind, why, left, left == 1 and '' or 's')
end

local function watchBlackFlag(car, s)
  if s.blackFlag then return end
  local due, sg = s.pendingDue[1], s.stopAndGoDue[1]
  if sg and (not due or sg.lap < due.lap) then due = sg end
  -- After the flag, too late: Pit Box turns it into time.
  if not due or car.isRaceFinished or car.lapCount < due.lap + BLACK_FLAG_LAPS then return end
  blackFlag(car, due.rule, 'Black flag: disqualified, ' .. due.rule:gsub('_', ' ') .. ' not served')
end

local function letParkedGo()
  for _, i in ipairs(parked) do
    if i == 0 then physics.setCarNoInput(false) else physics.setAINoInput(i, false) end
  end
  parked = {}
end

local function watch(i)
  local car = ac.getCar(i)
  if not car or not car.isConnected then return end
  local s = stateOf(i, car)
  local race = isRace()
  ownOf(i, car)
  if not s.seated then
    s.seated = true
    seatForSession(i, car, s)
  end
  -- Out at the black flag: judged no more (DISC§6.6).
  if s.blackFlag then return end
  if race then watchStart(i, car, s) end
  local out = watchExcursion(car, s, race)
  watchLap(i, car, s, race, out)
  watchTrack(car, s, race)

  local crew = race and crewOf(i)
  if crew then watchRelay(i, car, s, crew) end
  if race and rules.mandatory_stop then
    watchStop(i, car, s)
  elseif race and sinceStart() then
    -- A stop-and-go to serve outside a mandatory stop (DISC§6.6).
    measureStop(i, car, s, nil, sinceStart())
  end
  if race and rules.black_flag then watchBlackFlag(car, s) end

  -- The allocation left, said as the player enters the pit lane.
  if race and s.allocation and i == 0 and car.isInPitlane and not s.inPitlane then tellFuel(car, s.allocation) end
  if race and i == 0 and car.isInPitlane and not s.inPitlane then tyresAtEntry(car, s) end

  watchPitStop(i, car, s, race)
  watchPitLane(i, car, s, race)

  if rules.drs and canAct and car.physicsAvailable then watchDrs(i, car, s) end
end

-- Each car's best lap in each qualifying session of the launch, by the
-- game's session index, kept from one session to the next as the script
-- is: a grid made from the best of them (DISC§9.2) is shown as such.
local qualiBests = {}
local function kindOf(index)
  local s = job.sessions and job.sessions[index + 1]
  return s and s[1] or ''
end
local function timedQualifying(kind)
  return kind:find('qualifying') ~= nil and kind ~= 'one_lap_qualifying'
end
local function noteQualiBests()
  if not timedQualifying(kindOf(sim.currentSessionIndex)) then return end
  local here = qualiBests[sim.currentSessionIndex] or {}
  qualiBests[sim.currentSessionIndex] = here
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and (car.bestLapTimeMs or 0) > 0 then here[i] = car.bestLapTimeMs end
  end
end

-- A car's time for the grid: its best of every qualifying so far when the
-- grid is the best of them, else of this session; nil without one. With it,
-- the session it was set in when that is an earlier one ('Q1', 'Q2'...).
local function gridBest(i)
  local car = ac.getCar(i)
  local best, from = car and (car.bestLapTimeMs or 0) > 0 and car.bestLapTimeMs or nil, sim.currentSessionIndex
  if rules.best_of_qualifying then
    for index, bests in pairs(qualiBests) do
      local ms = bests[i]
      if ms and (not best or ms < best) then best, from = ms, index end
    end
  end
  if not best or from == sim.currentSessionIndex then return best, nil end
  local n = 0
  for index = 0, from do
    if timedQualifying(kindOf(index)) then n = n + 1 end
  end
  return best, 'Q' .. n
end

-- A car's place on the grid as it stands: the game's, or with a best of
-- the qualifyings, 1 + the cars with a better time.
local function gridPlace(i)
  if not rules.best_of_qualifying then return ac.getCar(i).racePosition end
  local mine = gridBest(i)
  if not mine then return nil end
  local place = 1
  for j = 0, sim.carsCount - 1 do
    local other = j ~= i and gridBest(j)
    if other and other < mine then place = place + 1 end
  end
  return place
end

-- What Pit Box will add to the player's race at the finish, from what the
-- app called and noted (as `stewarding::judge`): seconds, and whether a
-- missed stop disqualifies.
local function owedAtFinish(s)
  -- Out at the black flag: disqualified, nothing to add (DISC§6.6).
  if s.blackFlag then return 0, true end
  local seconds = (s.dueSeconds or 0) + (s.jumpSeconds or 0) + s.pending * DRIVE_THROUGH_S
  for _, sec in ipairs(s.stopAndGo) do seconds = seconds + DRIVE_THROUGH_S + sec end
  return seconds, s.missedStop == true
end

-- The end of the player's session, said once (DISC§6.5): a race's finish
-- with its place on the road and what is still to add; a qualifying's,
-- once the time is up and the player's last lap done, with the place.
local endSaid = false
local timeUp = nil
local function watchEnd()
  local car = ac.getCar(0)
  local s = was[0]
  if endSaid or not car or not s then return end
  if isRace() then
    if not car.isRaceFinished then return end
    endSaid = true
    local seconds, dq = owedAtFinish(s)
    local text = string.format('Race over: P%d on the road', car.racePosition)
    -- What the unserved penalties became, as Pit Box converts them.
    local unserved = s.pending * DRIVE_THROUGH_S
    for _, sec in ipairs(s.stopAndGo) do unserved = unserved + DRIVE_THROUGH_S + sec end
    if s.blackFlag then
      text = text .. ', DQ: black flag'
    elseif dq then
      text = text .. ', DQ: stop missed'
    elseif compoundsOwed(s) then
      dq = true
      text = text .. ', DQ: one dry compound'
    elseif seconds > 0 then
      text = text .. string.format(', +%d s', seconds)
      if unserved > 0 then text = text .. string.format(' (+%d s unserved)', unserved) end
    end
    tell(car, text, dq and 'bad' or seconds > 0 and 'warn' or 'info', dq and { said = 'disqualified' } or nil)
    return
  end
  -- The one lap says its own end (`onelap.lua`); the time left is CSP's.
  if not timedQualifying(kindOf(sim.currentSessionIndex)) or not sim.sessionTimeLeft then return end
  if not timeUp then
    if sim.isSessionStarted and sim.sessionTimeLeft <= 0 then timeUp = car.lapCount end
    return
  end
  -- After the flag: the lap the player is on counts still.
  if car.lapCount == timeUp and not car.isInPit then return end
  endSaid = true
  local best = gridBest(0)
  tell(car, best and string.format('Qualifying over: P%d, %s', gridPlace(0), windows.lapTime(best))
    or 'Qualifying over: no time', 'good')
end

local saveTimer = 0
local function choosePenalties()
  local m = rules.modern and windows.modernPenalties() and rules.modern or nil
  for _, k in ipairs(PERIOD_KEYS) do rules[k] = period[k] end
  if m then
    rules.jump_start, rules.track_limits, rules.pit_lane_speed = m.jump_start, m.track_limits, m.pit_lane_speed
    -- The black flag and the yellow flags are today's too.
    rules.pit_lane_penalty, rules.pit_lane_fine, rules.jump_heavy_m = nil, nil, nil
    rules.track_gain_seconds = m.track_gain_seconds
    rules.cut_stop_and_go, rules.safety_car_stop_and_go, rules.restart_disqualifies = false, false, false
  end
  if rules.modern then note(ac.getCar(0), 'penalties', { modern = m ~= nil }) end
end

function script.update(dt)
  if not journal or sim.isReplayActive then return end
  if sim.currentSessionIndex ~= session then
    session, was, started, wetNoted = sim.currentSessionIndex, {}, false, false
    playerOut = false
    raceStart, windowClosed = nil, false
    paced, formationDone, stagesDone, pitRoadShown = nil, false, 0, 'open'
    incident, requested = false, false
    endSaid, timeUp = false, nil
    letParkedGo()
    yellowUntil = nil
    choosePenalties()
  end
  if canAct then
    local s = job.sessions and job.sessions[sim.currentSessionIndex + 1]
    onelap.update(s and s[1])
  end
  -- A rolling start's race starts at its green (`green`), held or not: a
  -- window must not open during the formation lap (DISC§6.3).
  if isRace() and sim.isSessionStarted and not raceStart and not rules.rolling_start then
    raceStart = sim.currentSessionTime
  end
  local stop = isRace() and rules.mandatory_stop
  if stop and not windowClosed and sinceStart() and windowOver(stop) then
    note(ac.getCar(0), 'stop_window_closed', {})
    windowClosed = true
    for i, s in pairs(was) do
      local car = ac.getCar(i)
      judgeOutside(car, s)
      -- As `judge_stops`: a stop still missing once the window has closed disqualifies.
      if s.inside + s.judgedOutside < (stop.count or 1) then
        s.missedStop = true
        tell(car, 'Mandatory stop missed: disqualified at the finish', 'bad', { said = 'stop missed · disqualified' })
      end
    end
  end
  if not wetNoted and isWet() then
    note(ac.getCar(0), 'wet', {})
    wetNoted = true
  end
  for i = 0, sim.carsCount - 1 do
    watch(i)
  end
  if isRace() and sim.isSessionStarted then pace() end
  noteQualiBests()
  watchEnd()
  if sim.isSessionStarted then started = true end
  windows.update()
  saveTimer = saveTimer - dt
  if dirty and saveTimer <= 0 then
    save()
    saveTimer = SAVE_EVERY
  end
end

ac.onRelease(function()
  if journal and dirty then save() end
end)

-- The test mode's window (a development build of Pit Box,
-- docs/essais-championnats/): the player's car on autopilot for a trial
-- without a wheel, the last messages and the last facts of the journal. A
-- window of its own: the main one stays small for everyone else.
local autopilot = false
-- The calls whose release failed in the game, for a trial to play again by
-- hand (docs/essais-championnats/csp-en-jeu.md): each button makes the call
-- as it is, nothing else.
local probes = { parked = false, aiParked = false }
local function probeButtons()
  ui.text('Probes (csp-en-jeu.md):')
  if ui.button(probes.parked and 'setCarNoInput: on' or 'setCarNoInput: off') then
    probes.parked = not probes.parked
    physics.setCarNoInput(probes.parked)
  end
  if ui.button('lockUserControlsFor(10)') then physics.lockUserControlsFor(10) end
  if ui.button('lockUserControlsFor(0)') then physics.lockUserControlsFor(0) end
  if sim.carsCount > 1 and ui.button(probes.aiParked and 'setAINoInput(1): on' or 'setAINoInput(1): off') then
    probes.aiParked = not probes.aiParked
    physics.setAINoInput(1, probes.aiParked)
  end
end

function windowTest()
  if not (job and job.test and journal) then
    ui.text('Only in a development build of Pit Box.')
    return
  end
  if canAct and ui.button(autopilot and 'Autopilot: on' or 'Autopilot: off') then
    autopilot = not autopilot
    physics.setCarAutopilot(autopilot, true)
  end
  if canAct then probeButtons() end
  -- Why a trial makes no time: CSP's autopilot invalidates the lap it
  -- starts in (`physics.setCarAutopilot`, CSP's lua-sdk), a cut the lap.
  local car = ac.getCar(0)
  if car then
    local valid = car.isLapValid == nil and '?' or car.isLapValid and 'valid' or 'invalid'
    ui.text(string.format('Lap %d: %s, cuts %d, best %s', car.lapCount, valid, car.lapCutsCount,
      car.bestLapTimeMs and car.bestLapTimeMs > 0 and clock(car.bestLapTimeMs) or '-'))
  end
  ui.text('Messages:')
  local said = windows.said
  for k = math.max(1, #said - 5), #said do ui.text(clock(said[k].t) .. '  ' .. said[k].text) end
  ui.text('Journal:')
  local events = journal.events
  for k = math.max(1, #events - 9), #events do
    local e = events[k]
    ui.text(string.format('%s  lap %d  car %d  %s', clock(e.time_ms), e.lap or 0, e.car, e.kind))
  end
end

function windowMain()
  ui.text('Pit Box Referee: ' .. status)
  if journal then
    ui.text('Physics: ' .. (journal.physics and 'allowed' or 'refused'))
    ui.text('Events: ' .. #journal.events)
    -- DISC§6.4: the player may call the safety car out.
    if rules.safety_car and canAct and isRace() and sim.isSessionStarted and not paced and not requested then
      if ui.button('Call the safety car') then requested = true end
    end
    -- DISC§6.6: before the safety car's period, yellow flags instead.
    if rules.yellow_flags and isRace() and sim.isSessionStarted and not yellowUntil and not requested then
      if ui.button('Show yellow flags') then requested = true end
    end
  end
end

-- What the windows read (`windows.lua`): the job, the rules, each car's
-- state, and what the referee computes.
local function sessionOf()
  return job and job.sessions and job.sessions[sim.currentSessionIndex + 1]
end

-- What the pace window says to the player (DISC§6.5): the pit lane's limit, or
-- the pace held on a formation lap or behind the safety car, with the car
-- followed (ahead) or, leading the file, the one behind; nil otherwise.
local function paceInfo()
  local car = ac.getCar(0)
  -- Out at the black flag: nothing more to drive by (DISC§6.6).
  if not car or playerOut then return nil end
  -- The limit in every session it holds: a fine outside the race (DISC§6.6).
  if car.isInPitlane and rules.pit_lane_speed and (isRace() or rules.pit_lane_fine) then
    return {
      kind = 'pit',
      speed = car.speedKmh,
      target = pitLimit(),
      over = car.speedKmh > pitLimit() + PIT_MARGIN_KMH,
      called = was[0] and was[0].speeding,
    }
  end
  if not isRace() then return nil end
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
if job then
  job.context = job.context or {}
  job.context.cars = job.context.cars or {}
  job.context.pay = job.context.pay or {}
end
windows.install({
  -- What speeding in the pit lane costs now, as the alert says it.
  pitPenalty = pitPenaltyWord,
  -- The player out at the black flag, this session.
  out = function() return playerOut end,
  job = job,
  rules = rules,
  sim = sim,
  state = function(i) return was[i] end,
  driveThroughS = DRIVE_THROUGH_S,
  kind = function()
    local s = sessionOf()
    return s and s[1]
  end,
  pay = function() return job and job.context.pay[sim.currentSessionIndex + 1] end,
  oneLap = onelap.status,
  pace = paceInfo,
  stopAt = function(car) return windowAt(rules.mandatory_stop, car) end,
  gridBest = gridBest,
  gridPlace = gridPlace,
  -- The player's crew in the race: the current stint's time left (nil
  -- without a limit; below 0 over it) and who takes the wheel at the next
  -- stop; nil without a crew.
  relay = function()
    local crew = isRace() and crewOf(0)
    local s = was[0]
    if not (crew and s and s.stintStart) then return nil end
    local next = s.seat == 1 and nextSeat(crew, s) or 1
    return { left = stintLeft(s), next = next == 1 and 'you' or seatName(crew, 0, next) }
  end,
  -- The laps left to start the stop in its window, at least one while it is
  -- open; nil before the first lap timed (a window in minutes).
  stopLapsLeft = function(car)
    local stop = rules.mandatory_stop
    local at, _, to = windowAt(stop, car)
    if not at then return nil end
    if byDistance(stop) then
      local laps = (ac.getSession(sim.currentSessionIndex).laps or 0) - formationLaps()
      return math.max(1, math.ceil((to - at) / 1000 * laps))
    end
    local lap = car.previousLapTimeMs > 0 and car.previousLapTimeMs or car.bestLapTimeMs
    if not lap or lap <= 0 then return nil end
    local left = math.ceil((to - at) / lap)
    -- A window in minutes may outlast the race (seen on the bench: 11 laps
    -- left of a window, 6 of the race): the finish comes first.
    local laps = ac.getSession(sim.currentSessionIndex).laps or 0
    if laps > 0 then left = math.min(left, laps - car.lapCount) end
    return math.max(1, left)
  end,
  compoundsOwed = function()
    local s = was[0]
    return s ~= nil and isRace() and compoundsOwed(s)
  end,
  -- Whether Pit Box will disqualify car `i` from the race, as far as the app
  -- knows it now (as `stewarding::judge`): a stop missing once its window
  -- closed, or the player over the line on one dry compound.
  disqualified = function(i)
    local s = was[i]
    if not (s and isRace()) then return false end
    return s.missedStop == true or s.blackFlag ~= nil or (i == 0 and ac.getCar(0).isRaceFinished and compoundsOwed(s))
  end,
  gapAhead = gapAhead,
  -- What Pit Box will add to a car's race at the finish, the player's when
  -- `i` is nil: seconds, and whether it disqualifies (as `watchEnd` says it).
  owed = function(i)
    local s = was[i or 0]
    if not s then return nil end
    local seconds, dq = owedAtFinish(s)
    return { seconds = seconds, dq = dq or ((i or 0) == 0 and isRace() and compoundsOwed(s)) }
  end,
  gapBehind = function(car)
    for j = 0, sim.carsCount - 1 do
      local other = ac.getCar(j)
      if other and other.racePosition == car.racePosition + 1 then return gapAhead(other) end
    end
    return nil
  end,
  -- The race's lap the car is on, and the race's laps, the formation lap of
  -- a rolling start counted in neither (the game counts it); nil laps in a
  -- race on time.
  racing = function(car)
    local laps = (ac.getSession(sim.currentSessionIndex).laps or 0) - formationLaps()
    local lap = math.max(1, car.lapCount + 1 - formationLaps())
    if laps <= 0 then return lap, nil end
    return math.min(lap, laps), laps
  end,
  formation = formationLaps,
  -- The player is to come in: a penalty to serve, or a mandatory stop in
  -- its window and not made.
  dueText = function(car)
    return was[car.index] and dueText(car)
  end,
  stopDue = function(car)
    local s = was[car.index]
    if not s then return false end
    if s.pending > 0 or #s.stopAndGo > 0 then return true end
    local stop = isRace() and rules.mandatory_stop
    if not stop or s.inside >= (stop.count or 1) then return false end
    local at, from, to = windowAt(stop, car)
    return at ~= nil and at >= from and at < to
  end,
})
