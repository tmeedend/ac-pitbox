-- Pit Box Referee: watches a championship session and keeps its journal
-- (docs/SPEC-disciplines.md DISC§6).
--
-- Pit Box links this app into `apps/lua` for one session and writes a job
-- naming the session and the rules judged. This first version observes: it
-- notes, car by car, what the rules will be judged on — excursions with four
-- wheels out and the game's own cuts, contacts, pit stops (fuel and compound
-- before and after), the top speed in the pit lane — and, when the season
-- bans DRS outside one second, keeps it shut for everyone, noting every time
-- it opened all the same. What it finds decides how the rules are enforced.
--
-- Without a job file this script does nothing: it is loaded with the game
-- (`LAZY = NONE`) because nobody opens its window.

local WORK = ac.getFolder(ac.FolderID.ACDocuments) .. '/pitbox_referee'
local JOB_FILE = WORK .. '/job.json'
local JOURNAL_FILE = WORK .. '/journal.json'
-- How often the journal is written while something changed, in seconds: the
-- game may be closed at any time, and what is not on disk is lost.
local SAVE_EVERY = 5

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
local judged = job and job.judged or {}
local blockDrs = judged.drs_one_second == true
local journal = job and {
  championship_id = job.championship_id,
  round_id = job.round_id,
  launch = job.launch,
  csp = ac.getPatchVersionCode(),
  physics = physics.allowed(),
  cars = sim.carsCount,
  drs_blocked = false,
  events = {},
} or nil
local dirty = journal ~= nil
local status = job and 'watching' or 'idle'

if job and not journal.physics then
  -- DISC§6: said on screen when physics access is refused; the journal is
  -- still kept, since everything read here is readable without it.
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

-- What each car was doing at the previous frame.
local was = {}
local function stateOf(i, car)
  local s = was[i]
  if not s then
    s = {
      outside = false,
      outsideSince = 0,
      cuts = car.lapCutsCount,
      collided = car.collidedWith,
      inPit = car.isInPit,
      inPitlane = car.isInPitlane,
      pitlaneTop = 0,
      fuel = car.fuel,
      compound = car.compoundIndex,
      drsLap = -1,
    }
    was[i] = s
  end
  return s
end

local function watch(i)
  local car = ac.getCar(i)
  if not car or not car.isConnected then return end
  local s = stateOf(i, car)

  -- Four wheels out: one excursion from the moment they leave to the moment
  -- one comes back, with its length.
  local out = car.wheelsOutside >= 4
  if out and not s.outside then
    s.outsideSince = sim.currentSessionTime
  elseif not out and s.outside then
    note(car, 'off_track', { length_ms = math.floor(sim.currentSessionTime - s.outsideSince) })
  end
  s.outside = out

  -- The game's own cut counter, to compare with the excursions above.
  if car.physicsAvailable then
    if car.lapCutsCount > s.cuts then note(car, 'cut', { count = car.lapCutsCount }) end
    s.cuts = car.lapCutsCount
  end

  -- A contact starts when the car touches something it was not touching.
  if car.collidedWith ~= -1 and s.collided == -1 then
    note(car, 'contact', {
      with = car.collidedWith == 0 and 'track' or car.collidedWith - 1,
      depth = car.collisionDepth,
      speed_kmh = car.speedKmh,
    })
  end
  s.collided = car.collidedWith

  -- A pit stop: what the car had when it stopped, and when it left.
  if car.isInPit and not s.inPit then
    s.fuel, s.compound = car.fuel, car.compoundIndex
  elseif s.inPit and not car.isInPit then
    note(car, 'pit_stop', {
      fuel_before = s.fuel,
      fuel_after = car.fuel,
      compound_before = s.compound,
      compound_after = car.compoundIndex,
    })
  end
  s.inPit = car.isInPit

  -- The pit lane: its top speed, noted on the way out.
  if car.isInPitlane then
    s.pitlaneTop = math.max(s.pitlaneTop, car.speedKmh)
  elseif s.inPitlane then
    note(car, 'pit_lane', { top_kmh = s.pitlaneTop })
    s.pitlaneTop = 0
  end
  s.inPitlane = car.isInPitlane

  -- DRS kept shut: noted once a lap when it opened all the same, then shut.
  if blockDrs and car.physicsAvailable and car.drsActive then
    if s.drsLap ~= car.lapCount then
      note(car, 'drs_open', {})
      s.drsLap = car.lapCount
    end
    if journal.physics then physics.setCarDRS(i, false) end
  end
end

-- DRS disallowed for every car, again every second: a car joining late, or a
-- session restarting, is caught too.
local drsTimer = 0
local function blockDrsForAll()
  for i = 0, sim.carsCount - 1 do
    physics.allowCarDRS(i, true)
  end
  journal.drs_blocked = true
end

local saveTimer = 0
function script.update(dt)
  if not journal or sim.isReplayActive then return end
  if blockDrs and journal.physics then
    drsTimer = drsTimer - dt
    if drsTimer <= 0 then
      blockDrsForAll()
      drsTimer = 1
    end
  end
  for i = 0, sim.carsCount - 1 do
    watch(i)
  end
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
