-- Pit Box Referee: watches a championship session, enforces what can be
-- enforced during the race, and keeps the session's journal
-- (docs/SPEC-disciplines.md DISC§5, DISC§6).
--
-- Pit Box links this app into `apps/lua` for one session and writes a job:
-- the session, its cars and the season's sanctions. The app notes facts car
-- by car — excursions with four wheels out, contacts, pit stops, the pit
-- lane, the start — and acts on its own where the rule is plain: DRS shut
-- outside one second, fuel added put back when refuelling is banned or
-- beyond a car's allocation, an AI's tank filled for a race without
-- refuelling, a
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
-- The formation lap and the safety car are in `pacing.lua`, a one-lap
-- qualifying the player runs alone in `onelap.lua` (DISC§13.2).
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
-- stop-and-go), and the laps a penalty may stay unserved before the black flag
-- where the job, an older one, gives none.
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
local pacing = require('pacing')
local probes = require('probes')
local rules = job and job.sanctions or {}
local lex = require('lexicon')
lex.set(rules.american, rules.stock_car)
-- The game's own speed unit, Options > General: CSP's `useImperialUnits`.
lex.setUnits(function() return ac.getUI().useImperialUnits end)
-- The sanctions the player drives under (DISC§6.6): the period's, or today's
-- (`rules.modern`) under « Penalties: modern », chosen as each session starts
-- and noted, for Pit Box to judge by the same on the way back.
local PERIOD_KEYS = { 'jump_start', 'jump_heavy_m', 'track_limits', 'pit_lane_speed', 'pit_lane_penalty', 'pit_lane_fine',
  'black_flag', 'black_flag_laps', 'yellow_flags', 'track_gain', 'track_gain_seconds', 'cut_stop_and_go', 'safety_car_stop_and_go',
  'restart_disqualifies', 'late_penalty' }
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

-- The race the game starts by itself after a qualifying launched alone
-- (DISC§9.2): the championship knows none in this launch.
local hasRace = false
for _, s in ipairs(job and job.sessions or {}) do
  if s[1] == 'race' or s[1] == 'sprint_race' then hasRace = true end
end
local function strayRace()
  return isRace() and job ~= nil and job.sessions ~= nil and #job.sessions > 0 and not hasRace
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

local function blackFlagLaps() return rules.black_flag_laps or BLACK_FLAG_LAPS end

-- A period with no penalty served in the race (DISC§6.6): what would call
-- one is the black flag at once. True once flagged.
local function flaggedAtOnce(car, rule)
  if not rules.black_flag or blackFlagLaps() > 0 then return false end
  blackFlag(car, rule, 'Black flag: disqualified, ' .. rule:gsub('_', ' '))
  return true
end

local function driveThrough(car, rule)
  local s = was[car.index]
  if s.blackFlag or flaggedAtOnce(car, rule) then return end
  s.pending = s.pending + 1
  s.pendingRules[#s.pendingRules + 1] = rule
  s.pendingDue[#s.pendingDue + 1] = { lap = car.lapCount, rule = rule }
  note(car, 'drive_through', { rule = rule })
  if not canAct then return end
  -- Said and judged here alone: the game's own penalty (`setCarPenalty`) puts
  -- up its own banner and spoils the lap.
  if car.index == 0 then
    local said = rule:gsub('_', ' ')
    tell(car, string.format('Drive-through: box within %d laps', blackFlagLaps()), 'bad',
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
-- (`stewarding::judge_stops`); the app judges them the same way during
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

probes.install({ tyreKms = tyreKms })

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
  if s.blackFlag or flaggedAtOnce(car, rule or 'mandatory_stop') then return end
  s.stopAndGo[#s.stopAndGo + 1] = seconds
  s.stopAndGoDue[#s.stopAndGoDue + 1] = { lap = car.lapCount, rule = rule or 'mandatory_stop' }
  note(car, 'stop_and_go', { seconds = seconds, rule = rule })
  if not canAct then return end
  if car.index == 0 then
    local said = rule and (' · ' .. rule:gsub('_', ' ')) or ''
    tell(car, string.format('Stop-go %d s: box within %d laps', seconds, blackFlagLaps()), 'bad',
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

-- The litres car `i` needs for a race without refuelling (DISC§6): the game's
-- own reckoning — the lap over the car's `KM_PER_LITER`, at the consumption
-- rate, 10 % more —, which it makes for a stint of the AIs, not for the race
-- (seen: 7 to 9 laps of fuel for 35). `fuelPerLap` stayed at 0 there. Nil in
-- a race on time, or for a car that does not say.
local function fuelToFinish(i)
  local laps = ac.getSession(sim.currentSessionIndex).laps or 0
  if not rules.refuelling_banned or laps <= 0 then return nil end
  local kmPerLitre = ac.INIConfig.carData(i, 'fuel_cons.ini'):get('FUEL_EVAL', 'KM_PER_LITER', 0)
  if kmPerLitre <= 0 then return nil end
  return laps * sim.trackLengthM / 1000 / kmPerLitre * (sim.fuelConsumptionRate or 1) * 1.1
end

-- The game calls no AI in for fuel it could not keep. It counts anew from
-- each stop: more laps than the race has, whenever it is told.
local function keepOut(i)
  physics.setAILapsToComplete(i, ac.getSession(sim.currentSessionIndex).laps + 1)
end

-- Before the start, while the tank can still be filled: the player short of
-- fuel is told, in the setup menu and once more on the grid.
local function tellShort(car, s)
  local where = sim.isInMainMenu and 'menu' or 'grid'
  if s.fuelChecked == where then return end
  s.fuelChecked = where
  local needed = fuelToFinish(0)
  if needed and car.fuel < needed then
    tell(car, string.format('No refuelling: %.0f L on board, at least %.0f L to finish', car.fuel, needed), 'warn')
  end
end

-- At the start: an AI gets the fuel to finish, as far as its tank holds.
local function fillAI(i, car, s)
  local needed = fuelToFinish(i)
  if not needed then return end
  s.keptOut = true
  keepOut(i)
  local litres = math.min(needed, car.maxFuel)
  note(car, 'start_fuel', { before = car.fuel, needed = needed })
  if car.fuel < litres then physics.setCarFuel(i, litres) end
end

-- The start: a car that left its slot before it, and its compound. A
-- rolling start judges the jump on the line instead (`green`).
local function watchStart(i, car, s)
  if not sim.isSessionStarted then
    s.jump = math.max(s.jump, math.min(ahead(s.grid, car.splinePosition), ahead(car.splinePosition, s.grid)))
    if i == 0 then tellShort(car, s) end
  elseif not started then
    note(car, 'race_start', { compound = car.compoundIndex })
    s.compounds, s.compoundCount = { [car.compoundIndex] = true }, 1
    if rules.fuel then startFuel(i, car, s) end
    if i ~= 0 and canAct then fillAI(i, car, s) end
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
    if other and other.isConnected and pacing.running(other) and not other.isRaceFinished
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

-- First of the cars scored (DISC§6.6): the ones ahead of it on the road not
-- scored, or laps down for it.
-- shortcut: a car with laps lost never leads here, even if it laps the field;
-- compare laps as `windows.classified` if one ever does.
local function leadsScored(car)
  local unscored = function(j) return was[j] and (was[j].unscoredFrom or (was[j].lapsLost or 0) > 0) end
  if unscored(car.index) then return false end
  for j = 0, sim.carsCount - 1 do
    local other = ac.getCar(j)
    if other and other.racePosition < car.racePosition and not unscored(j) then return false end
  end
  return true
end

-- A lap led: first at the line once the race is under way. The player's
-- pass by the pits shows the pit board.
local function watchLap(i, car, s, race, out)
  if car.lapCount ~= s.lapSeen then
    local at = wrap(car.splinePosition)
    -- Near the spline's start only: a counter that moved elsewhere is no line.
    if not line and car.lapCount == s.lapSeen + 1 and math.abs(at) < 0.15 then line = at end
    if race and sim.isSessionStarted and car.lapCount > formationLaps() and leadsScored(car) then s.led = true end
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

-- A car this close to its grid slot this long after the lights is slow to
-- leave, not an incident: some AI need it (seen in the game, half the field
-- of a mod track). Past that it blocks the track like another.
local GRID_M, GRID_MS = 50, 30000
local function onGrid(car, s)
  return sim.currentSessionTime < GRID_MS and math.abs(wrap(car.splinePosition - s.gridAt)) * sim.trackLengthM < GRID_M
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

  -- A car stopped once the race is under way: on the track itself, the serious
  -- incident that calls the safety car out (DISC§6.4), noted once per stop;
  -- off it, it is in nobody's way (`watchStuck`).
  if not sim.isSessionStarted or not s.gridAt then s.gridAt = car.splinePosition end
  if race and sim.isSessionStarted and not car.isInPitlane and not car.isRaceFinished
    and car.speedKmh < pacing.STOPPED_KMH then
    s.stoppedSince = s.stoppedSince or sim.currentSessionTime
    s.blockingSince = car.wheelsOutside < 4 and not onGrid(car, s) and (s.blockingSince or sim.currentSessionTime) or nil
    if (rules.safety_car or rules.yellow_flags) and not s.stoppedNoted and s.blockingSince
      and sim.currentSessionTime - s.blockingSince >= pacing.STOPPED_MS then
      s.stoppedNoted = true
      pacing.incident()
      note(car, 'stopped', {})
    end
  else
    s.stoppedSince, s.blockingSince, s.stoppedNoted = nil, nil, false
  end
end

-- A pit stop: what the car had when it stopped, and when it left. Fuel
-- added where refuelling is banned, or beyond the allocation, is put back.
local function watchPitStop(i, car, s, race)
  if car.isInPit and not s.inPit then
    s.fuel, s.compound = car.fuel, car.compoundIndex
  elseif s.inPit and not car.isInPit then
    if s.keptOut then keepOut(i) end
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
local PIT_PENALTY_SAID = { stop_and_go = 'stop-go 10 s', drive_through = 'drive-through', seconds = '+5 s' }
-- What an excess of `over` km/h costs: the period's one sanction, or its step
-- of the 2025 scale.
local function pitPenaltyKind(over)
  local kind = rules.pit_lane_penalty
  if kind ~= 'graduated' then return kind == 'stop_and_go' and kind or 'drive_through' end
  if over > GRADUATED_STOP_AND_GO_KMH then return 'stop_and_go' end
  return over < GRADUATED_DRIVE_THROUGH_KMH and 'seconds' or 'drive_through'
end
-- What speeding in the pit lane costs this session, as the alert and the
-- pace window both say it: the period's penalty in the race, by the top speed
-- of this passage so far, its fine outside; nil where nothing is judged.
local function pitPenaltyWord(s)
  if isRace() then
    if pacing.underCaution() then return rules.pit_lane_speed and 'tail of the field' or nil end
    return rules.pit_lane_speed and PIT_PENALTY_SAID[pitPenaltyKind(s.pitlaneTop - pitLimit())] or nil
  end
  return rules.pit_lane_fine and 'fine' or nil
end
local function pitLanePenalty(car, s, over)
  local kind = pitPenaltyKind(over)
  if kind == 'stop_and_go' then
    stopAndGo(car, PERIOD_STOP_AND_GO_S, 'pit_lane_speed')
  elseif kind == 'seconds' then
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

local PIT_ROAD_CLOSED = {
  closed = 'Pits closed under the safety car',
  lapped = 'Pits closed to lapped cars: lead lap first',
  stage = 'Pits closed: stage ending',
}
local function watchPitLane(i, car, s, race)
  -- Pits closed: the player only, the AI do not know, and the app itself
  -- calls them in.
  if i == 0 and car.isInPitlane and not s.inPitlane and race then
    local state = pacing.pitRoad(car)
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
      -- Said as it happens, again when a greater excess costs more; the
      -- sanction itself is called on the way out.
      if race and rules.pit_lane_speed and canAct then
        local what = pitPenaltyWord(s)
        if what ~= s.speedingSaid then
          s.speedingSaid = what
          tell(car, 'Speeding in the pit lane: ' .. what, 'bad', { said = what .. ' · pit speeding' })
        end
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
      if race and pacing.underCaution() then
        s.enteredClosed = 'tail_of_field' -- under caution: the tail of the field, not a pass-through
      elseif race then
        pitLanePenalty(car, s, over)
      elseif rules.pit_lane_fine then
        pitLaneFine(car, over)
      end
    end
    -- Called on the way out, so that this passage does not serve it.
    if s.enteredClosed == 'tail_of_field' then
      if i == 0 then pacing.tailOfField(car, s) end
    elseif s.enteredClosed then
      driveThrough(car, s.enteredClosed)
    end
    s.enteredClosed = nil
    s.pitlaneTop, s.speeding, s.speedingSaid = 0, false, nil
  end
  s.inPitlane = car.isInPitlane
end

-- A penalty left unserved three laps after its call (DISC§6.6): out of the
-- race at the black flag, the car sent back to its box and kept there until
-- the session ends (`parked`, let go at the next one).
local parked = {}
local function park(car)
  physics.teleportCarTo(car.index, ac.SpawnSet.Pits)
  if car.index == 0 then physics.setCarNoInput(true) else physics.setAINoInput(car.index, true) end
  parked[#parked + 1] = car.index
end

-- An AI out of the race, sent to its box as at the black flag but not
-- disqualified: `reason`, 'stuck' off the track or 'stopped' on it, cleared by
-- the marshals (DISC§6.4).
local function retire(car, reason)
  local s = was[car.index]
  if s.retired or s.blackFlag or not canAct then return end
  s.retired, s.blockingSince = true, nil
  note(car, 'retired', { reason = reason })
  park(car)
end

-- An AI off the track that has not got `STUCK_M` further in `STUCK_MS`: stuck
-- (a car rocking against a wall is not at a standstill), it retires.
local STUCK_MS, STUCK_M = 20000, 15
local function watchStuck(car, s)
  local off = sim.isSessionStarted and not car.isInPitlane and not car.isRaceFinished and car.wheelsOutside >= 4
  local at = s.stuckAt
  if not off then
    s.stuckAt = nil
  elseif not at or math.abs(wrap(car.splinePosition - at.at)) * sim.trackLengthM > STUCK_M then
    s.stuckAt = { at = car.splinePosition, t = sim.currentSessionTime }
  elseif sim.currentSessionTime - at.t >= STUCK_MS then
    retire(car, 'stuck')
  end
end

-- `rule`: what disqualifies; `text`: what the player reads.
function blackFlag(car, rule, text)
  local s = was[car.index]
  if s.blackFlag then return end
  s.blackFlag, s.blockingSince = rule, nil
  note(car, 'black_flag', { rule = rule })
  tell(car, text, 'bad', { said = 'black flag · ' .. rule:gsub('_', ' ') })
  if car.index == 0 then playerOut = true end
  if canAct then park(car) end
end

-- The American series do not disqualify a car that ignores the black flag
-- (DISC§6.6): they stop its scoring, `unscoredFrom` its laps then, until it
-- serves the penalty. It races on; the laps run meanwhile are lost.
local function lapsWord(n) return n == 0 and 'no laps' or lex.laps(n) end
local function stopScoring(car, s, rule)
  s.unscoredFrom = car.lapCount
  local said = rule:gsub('_', ' ')
  note(car, 'black_flag', { rule = rule, not_scored = true })
  tell(car, 'Black flag: no longer scored, ' .. said .. ' not served', 'bad', { said = 'black flag · ' .. said })
  if car.index ~= 0 and canAct then physics.setAIPitStopRequest(car.index, true) end
end
local function resumeScoring(car, s)
  local lost = car.lapCount - s.unscoredFrom
  s.unscoredFrom, s.lapsLost = nil, (s.lapsLost or 0) + lost
  note(car, 'scoring_resumed', { laps_lost = lost })
  tell(car, 'Scoring resumes: ' .. lapsWord(lost) .. ' lost', 'warn', { said = 'scoring resumes · ' .. lapsWord(lost) .. ' lost' })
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

-- The penalty to serve first, and its name; nil with none.
local function firstDue(s)
  local due, sg = s.pendingDue[1], s.stopAndGoDue[1]
  if sg and (not due or sg.lap < due.lap) then return sg, string.format('Stop-and-go %d s', s.stopAndGo[1]) end
  return due, 'Drive-through'
end

-- What the player has to serve: `kind`, its name, `why`, its reason, `left`,
-- the laps left to serve it, this one included, never more than the race's,
-- and `last` when the black flag falls at the next line; nil with none.
local function dueOf(car)
  local s = was[car.index]
  local due, kind = nil, nil
  if s and not s.blackFlag then due, kind = firstDue(s) end
  if not due then return nil end
  local left = math.max(1, due.lap + blackFlagLaps() - car.lapCount)
  local laps = ac.getSession(sim.currentSessionIndex).laps or 0
  local race = laps > 0 and math.max(1, laps - car.lapCount) or math.huge
  return {
    kind = kind,
    why = REASON_SAID[due.rule] or (due.rule:gsub('_', ' ')),
    left = math.min(left, race),
    -- Not scored until it is served, however long that takes.
    unscored = s.unscoredFrom ~= nil,
    -- Over the finish line, it turns into time instead.
    last = rules.black_flag == true and left == 1 and race > 1,
  }
end

local function watchBlackFlag(car, s)
  -- After the flag, too late: Pit Box turns it into time.
  if s.blackFlag or car.isRaceFinished then return end
  local due = firstDue(s)
  local overdue = due and car.lapCount >= due.lap + blackFlagLaps()
  if s.unscoredFrom then
    if not overdue then resumeScoring(car, s) end
  elseif overdue and rules.black_flag_stops_scoring then
    stopScoring(car, s, due.rule)
  elseif overdue then
    blackFlag(car, due.rule, 'Black flag: disqualified, ' .. due.rule:gsub('_', ' ') .. ' not served')
  end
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
  -- Out at the black flag, or retired: judged no more (DISC§6.6).
  if s.blackFlag or s.retired then return end
  if race then watchStart(i, car, s) end
  local out = watchExcursion(car, s, race)
  watchLap(i, car, s, race, out)
  watchTrack(car, s, race)
  if race and i ~= 0 then watchStuck(car, s) end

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

-- What a penalty not served costs at the finish (as `stewarding::judge`):
-- the season's time for a drive-through, for a stop-and-go of `sec` seconds
-- (the season gives a 10 s one's), and all of a car's.
local function driveThroughCost()
  return rules.late_penalty and rules.late_penalty.drive_through or DRIVE_THROUGH_S
end
local function stopAndGoCost(sec)
  return (rules.late_penalty and rules.late_penalty.stop_and_go or DRIVE_THROUGH_S + 10) + sec - 10
end
local function unservedCost(s)
  local seconds = s.pending * driveThroughCost()
  for _, sec in ipairs(s.stopAndGo) do seconds = seconds + stopAndGoCost(sec) end
  return seconds
end

-- What Pit Box will add to the player's race at the finish, from what the
-- app called and noted (as `stewarding::judge`): seconds, and whether a
-- missed stop disqualifies.
local function owedAtFinish(s)
  -- Out at the black flag, or not scored: nothing to add (DISC§6.6).
  if s.blackFlag or s.unscoredFrom then return 0, true end
  return (s.dueSeconds or 0) + (s.jumpSeconds or 0) + unservedCost(s), s.missedStop == true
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
    local unserved = unservedCost(s)
    local lost = s.lapsLost or 0
    if lost > 0 and not dq then text = text .. ', ' .. lapsWord(lost) .. ' lost' end
    if s.unscoredFrom then
      text = text .. ', not scored: black flag'
    elseif s.blackFlag then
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
    tell(car, text, dq and 'bad' or (seconds > 0 or lost > 0) and 'warn' or 'info',
      dq and { said = s.unscoredFrom and 'not scored' or 'disqualified' } or nil)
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
  if not hasRace then tell(car, 'Leave the game now: the next race does not count', 'warn') end
end

local saveTimer = 0
local function choosePenalties()
  local m = rules.modern and windows.modernPenalties() and rules.modern or nil
  for _, k in ipairs(PERIOD_KEYS) do rules[k] = period[k] end
  if m then
    rules.jump_start, rules.track_limits, rules.pit_lane_speed = m.jump_start, m.track_limits, m.pit_lane_speed
    -- The black flag and the yellow flags are today's too.
    rules.pit_lane_penalty, rules.pit_lane_fine, rules.jump_heavy_m, rules.late_penalty = nil, nil, nil, nil
    rules.track_gain_seconds, rules.black_flag_laps = m.track_gain_seconds, m.black_flag_laps
    rules.cut_stop_and_go, rules.safety_car_stop_and_go, rules.restart_disqualifies = false, false, false
  end
  if rules.modern then note(ac.getCar(0), 'penalties', { modern = m ~= nil }) end
end

-- The race restarted from the game's menu: the same session, its clock back.
-- Between two sessions the clock reads -1.8e308, no restart.
local lastClock = nil
local function restarted()
  local t = sim.currentSessionTime
  if t < -1e12 then return false end
  local back = lastClock ~= nil and t < lastClock - 1000
  lastClock = t
  return back and isRace() and sim.currentSessionIndex == session
end

-- What the race left had noted: it is not the one that counts.
local function forgetRace()
  local kept = {}
  for _, e in ipairs(journal.events) do
    if e.session ~= session then kept[#kept + 1] = e end
  end
  journal.events, dirty = kept, true
end

function script.update(dt)
  if not journal or sim.isReplayActive then return end
  local again = restarted()
  if again then forgetRace() end
  if again or sim.currentSessionIndex ~= session then
    session, was, started, wetNoted = sim.currentSessionIndex, {}, false, false
    playerOut = false
    raceStart, windowClosed = nil, false
    pacing.reset()
    endSaid, timeUp = false, nil
    letParkedGo()
    choosePenalties()
    probes.reset()
  end
  -- Nothing to judge nor to hold: the windows only, to close them.
  if strayRace() then
    if dirty then save() end
    windows.update()
    return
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
  if isRace() and sim.isSessionStarted then pacing.update() end
  noteQualiBests()
  watchEnd()
  probes.update()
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

function windowTest()
  if not (job and job.test and journal) then
    ui.text('Only in a development build of Pit Box.')
    return
  end
  if canAct and ui.button(autopilot and 'Autopilot: on' or 'Autopilot: off') then
    autopilot = not autopilot
    physics.setCarAutopilot(autopilot, true)
  end
  probes.draw(canAct)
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
    if rules.safety_car and canAct and isRace() and sim.isSessionStarted and pacing.canCallSafetyCar() then
      if ui.button('Call the safety car') then pacing.request() end
    end
    -- DISC§6.6: before the safety car's period, yellow flags instead.
    if rules.yellow_flags and isRace() and sim.isSessionStarted and pacing.canShowYellowFlags() then
      if ui.button('Show yellow flags') then pacing.request() end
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
  if not car or playerOut or strayRace() then return nil end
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
  return pacing.info(car)
end
if job then
  job.context = job.context or {}
  job.context.cars = job.context.cars or {}
  job.context.pay = job.context.pay or {}
end
pacing.install({
  rules = rules,
  canAct = canAct,
  note = note,
  tell = tell,
  state = function(i) return was[i] end,
  line = function() return line end,
  raceStarts = function() raceStart = sim.currentSessionTime end,
  wrap = wrap,
  ahead = ahead,
  formationLaps = formationLaps,
  driveThrough = driveThrough,
  stopAndGo = stopAndGo,
  blackFlag = blackFlag,
  retire = retire,
  jumped = jumped,
  JUMP_M = JUMP_M,
  PERIOD_STOP_AND_GO_S = PERIOD_STOP_AND_GO_S,
})
windows.install({
  -- What speeding in the pit lane costs now, as the alert says it.
  pitPenalty = function() return was[0] and pitPenaltyWord(was[0]) end,
  -- The player out at the black flag, this session.
  out = function() return playerOut end,
  strayRace = strayRace,
  -- How the race is neutralised now, and whether a car is out of it.
  neutralised = pacing.neutralised,
  progress = pacing.progress,
  retired = function(i)
    local s = was[i]
    return s ~= nil and (s.retired == true or s.blackFlag ~= nil)
  end,
  job = job,
  rules = rules,
  sim = sim,
  state = function(i) return was[i] end,
  driveThroughCost = driveThroughCost,
  stopAndGoCost = stopAndGoCost,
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
    return s.missedStop == true or s.blackFlag ~= nil or s.unscoredFrom ~= nil or (i == 0 and ac.getCar(0).isRaceFinished and compoundsOwed(s))
  end,
  gapAhead = gapAhead,
  -- What Pit Box will add to a car's race at the finish, the player's when
  -- `i` is nil: seconds, whether it takes it out of the result, as « not
  -- scored » rather than disqualified, and the laps lost unscored (as `watchEnd` says it).
  owed = function(i)
    local s = was[i or 0]
    if not s then return nil end
    local seconds, dq = owedAtFinish(s)
    return { seconds = seconds, dq = dq or ((i or 0) == 0 and isRace() and compoundsOwed(s)), notScored = s.unscoredFrom ~= nil,
      lapsLost = s.lapsLost or 0 }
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
  due = dueOf,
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
