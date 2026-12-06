-- Pit Box Referee: watches a championship session, enforces what can be
-- enforced during the race, and keeps the session's journal
-- (docs/SPEC-disciplines.md DISC§5, DISC§6).
--
-- Pit Box links this app into `apps/lua` for one session and writes a job:
-- the session, its cars and the season's sanctions. The app notes facts car
-- by car — excursions with four wheels out, contacts, pit stops, the pit
-- lane, the start — and acts on its own where the rule is plain: DRS shut
-- outside one second, fuel added put back when refuelling is banned, a
-- drive-through called for speeding in the pit lane or a jump start, an AI
-- called in and held at its mandatory stop. What
-- needs the whole race (the excursions counted, a drive-through never served,
-- the compounds) Pit Box judges on the way back, from the journal
-- (`crates/championship/src/stewarding.rs`). A sanction is imposed during the
-- race on the player's car only; an AI's drive-through is a stop requested.
--
-- Without a job file this script does nothing: it is loaded with the game
-- (`LAZY = NONE`) because nobody opens its window.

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
local rules = job and job.sanctions or {}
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
  e.time_ms = math.floor(sim.currentSessionTime)
  journal.events[#journal.events + 1] = e
  dirty = true
end

local function isRace()
  return sim.raceSessionType == ac.SessionType.Race
end

local function isWet()
  return (sim.rainWetness or 0) > WET
end

-- Said to the player only: the AI hears nothing.
local function tell(car, text)
  if car.index == 0 then ac.setMessage('Pit Box', text, nil, 6) end
end

-- What each car was doing at the previous frame, for the current session.
local was = {}
local session = -1
local started = false
local wetNoted = false
-- The race's start, in session time, and whether the mandatory-stop window
-- has been noted closed.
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
      fuel = car.fuel,
      compound = car.compoundIndex,
      grid = car.splinePosition,
      jump = 0,
      drsFrom = nil,
      drsBlocked = false,
      drsLap = -1,
      laneEnteredAt = nil,
      boxSince = nil,
      stopCalled = false,
    }
    was[i] = s
  end
  return s
end

local function driveThrough(car, rule)
  local s = was[car.index]
  s.pending = s.pending + 1
  note(car, 'drive_through', { rule = rule })
  if not canAct then return end
  if car.index == 0 then
    physics.setCarPenalty(ac.PenaltyType.MandatoryPits, 3)
    tell(car, 'Drive-through: ' .. rule:gsub('_', ' '))
  else
    physics.setAIPitStopRequest(car.index, true)
  end
end

-- Metres along the lap from `from` to `to`, forward.
local function ahead(from, to)
  return ((to - from) % 1) * sim.trackLengthM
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

local function watch(i)
  local car = ac.getCar(i)
  if not car or not car.isConnected then return end
  local s = stateOf(i, car)
  local race = isRace()

  -- The start: a car that left its slot before it, and its compound.
  if race and not sim.isSessionStarted then
    s.jump = math.max(s.jump, math.min(ahead(s.grid, car.splinePosition), ahead(car.splinePosition, s.grid)))
  elseif race and sim.isSessionStarted and not started then
    note(car, 'race_start', { compound = car.compoundIndex })
    if rules.jump_start and s.jump > JUMP_M then
      note(car, 'jump_start', { distance_m = s.jump })
      if rules.jump_start == 'drive_through' then
        driveThrough(car, 'jump_start')
      else
        tell(car, 'Jump start: time added at the finish')
      end
    end
  end

  -- Four wheels out: one excursion from the moment they leave to the moment
  -- one comes back, with its length; the player told where they stand.
  local out = car.wheelsOutside >= 4
  if out and not s.outside then
    s.outsideSince = sim.currentSessionTime
  elseif not out and s.outside then
    note(car, 'off_track', { length_ms = math.floor(sim.currentSessionTime - s.outsideSince) })
    local limits = rules.track_limits
    if race and limits then
      s.excursions = s.excursions + 1
      if s.excursions <= limits.warnings then
        tell(car, string.format('Track limits: warning %d of %d', s.excursions, limits.warnings))
      else
        tell(car, string.format('Track limits: +%d s', limits.seconds))
      end
    end
  end
  s.outside = out

  -- The game's own cut counter, to compare with the excursions above.
  if car.physicsAvailable then
    if car.lapCutsCount > s.cuts then note(car, 'cut', { count = car.lapCutsCount }) end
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

  -- The mandatory stop (DISC§10.2): when its window opens, the player is
  -- told and an AI called in; an AI at its stop is held there long enough.
  -- Each stop is noted with its pit-lane entry and its time at the stop:
  -- Pit Box judges them on the way back.
  local stop = race and rules.mandatory_stop
  local t = sinceStart()
  if stop and t and t >= stop.from_ms and not s.stopCalled then
    s.stopCalled = true
    if car.index == 0 then
      tell(car, string.format('Mandatory stop: window open, stay at least %d s', math.floor(stop.min_ms / 1000)))
    elseif canAct then
      physics.setAIPitStopRequest(i, true)
    end
  end
  if stop and car.isInPitlane and not s.inPitlane then s.laneEnteredAt = t end
  if stop and car.isInPit and not s.inPit then
    s.boxSince = sim.currentSessionTime
    if car.index ~= 0 and canAct then physics.setAIStopCounter(i, stop.min_ms / 1000 + 0.5) end
  elseif stop and s.inPit and not car.isInPit and s.boxSince then
    note(car, 'stop', {
      from_start_ms = math.max(0, math.floor(s.laneEnteredAt or t or 0)),
      stationary_ms = math.floor(sim.currentSessionTime - s.boxSince),
    })
    s.boxSince = nil
  end

  -- A pit stop: what the car had when it stopped, and when it left. Fuel
  -- added where refuelling is banned is put back.
  if car.isInPit and not s.inPit then
    s.fuel, s.compound = car.fuel, car.compoundIndex
  elseif s.inPit and not car.isInPit then
    local reverted = false
    if race and rules.refuelling_banned and canAct and car.fuel - s.fuel > REFUEL_L then
      physics.setCarFuel(i, s.fuel)
      reverted = true
      tell(car, 'Refuelling is banned: fuel put back')
    end
    note(car, 'pit_stop', {
      fuel_before = s.fuel,
      fuel_after = car.fuel,
      compound_before = s.compound,
      compound_after = car.compoundIndex,
      reverted = reverted,
    })
  end
  s.inPit = car.isInPit

  -- The pit lane: its top speed, noted on the way out. Speeding calls a
  -- drive-through, served by the next passage; any passage serves one
  -- called before it.
  if car.isInPitlane then
    s.pitlaneTop = math.max(s.pitlaneTop, car.speedKmh)
    local limit = sim.speedLimitKmh > 0 and sim.speedLimitKmh or 80
    if car.speedKmh > limit + PIT_MARGIN_KMH then s.speeding = true end
  elseif s.inPitlane then
    note(car, 'pit_lane', { top_kmh = s.pitlaneTop })
    if s.pending > 0 then
      s.pending = s.pending - 1
      note(car, 'drive_through_served', {})
    end
    if race and s.speeding and rules.pit_lane_speed then driveThrough(car, 'pit_lane_speed') end
    s.pitlaneTop, s.speeding = 0, false
  end
  s.inPitlane = car.isInPitlane

  if rules.drs and canAct and car.physicsAvailable then watchDrs(i, car, s) end
end

local saveTimer = 0
function script.update(dt)
  if not journal or sim.isReplayActive then return end
  if sim.currentSessionIndex ~= session then
    session, was, started, wetNoted = sim.currentSessionIndex, {}, false, false
    raceStart, windowClosed = nil, false
  end
  if isRace() and sim.isSessionStarted and not raceStart then raceStart = sim.currentSessionTime end
  local stop = isRace() and rules.mandatory_stop
  if stop and not windowClosed and (sinceStart() or 0) >= stop.to_ms then
    note(ac.getCar(0), 'stop_window_closed', {})
    windowClosed = true
  end
  if not wetNoted and isWet() then
    note(ac.getCar(0), 'wet', {})
    wetNoted = true
  end
  for i = 0, sim.carsCount - 1 do
    watch(i)
  end
  if sim.isSessionStarted then started = true end
  saveTimer = saveTimer - dt
  if dirty and saveTimer <= 0 then
    save()
    saveTimer = SAVE_EVERY
  end
end

ac.onRelease(function()
  if journal and dirty then save() end
end)

function windowMain()
  ui.text('Pit Box Referee: ' .. status)
  if journal then
    ui.text('Physics: ' .. (journal.physics and 'allowed' or 'refused'))
    ui.text('Events: ' .. #journal.events)
  end
end
