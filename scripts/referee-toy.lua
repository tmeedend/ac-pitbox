-- The toy race the Pit Box app (src-tauri/resources/csp/pitbox_referee) runs
-- in outside the game, shared by its check run (referee-race.lua) and its
-- live bench (referee-live.lua): the stand-in game of referee-game.lua, eight
-- cars on a loop of `toy.TRACK_M` or a real track's length, the app's script
-- updated every `DT`.
--
-- The cars are a toy: steady speeds, no acceleration, a pit lane at the
-- line, the AI doing what the app asks at once. The race only exercises the
-- app's decisions and their timing: whether the game obeys them is for the
-- trial in the game.
--
-- Car 0, the player, is driven by a `driver`: a script in the recorded run,
-- the keyboard or a controller on the live bench. It answers what the toy
-- cannot decide for a player:
--   creep(race)     metres moved on the grid before the start, this frame;
--   speed(race, v)  m/s on the track, `v` being the player's own pace;
--   lane(race)      km/h in the pit lane;
--   pits(race)      whether the player takes the pit lane at its entry;
--   incidents(race) a frame's offs and touches (`wheelsOutside`, `collidedWith`);
--   handOver(race)  optional: whether the player, at the box, presses the
--                   app's hand-over (Ctrl+H) — the keyboard's own otherwise.
--
-- Whoever drives, the bench may ask the toy for what a test needs at once
-- (referee-live.lua's `pit` and `fault`): `race.ask`, the player into the
-- pits at the next entry, `{ lim, stop }` (on the limiter or too fast, at
-- the box or straight through); `race.offs`, that many excursions with four
-- wheels out, one after another; `race.gain`, the next of them past the car
-- ahead (a place gained off the track); `race.jump`, a jump start at the
-- lights or at the green of a rolling start.

local toy = {}

toy.TRACK_M = 4000
toy.DT = 0.1
-- The pit lane: in at the end of the lap, the box on the line, out after it.
toy.LANE_IN, toy.LANE_OUT = 0.95, 0.05
toy.LANE_KMH = 78
-- On the grid until then: a second for each of the five red lights, and one
-- before the first (the live bench draws them).
toy.START_MS = 6000
-- Litres burnt by km, fuel at the start, and what the player's stop adds.
local BURN = 0.5
local START_FUEL = 30
local REFUEL_L = 10
-- A DRS zone, as a share of the lap; an AI opens DRS there within this gap.
local DRS_FROM, DRS_TO, DRS_GAP_S = 0.10, 0.25, 1.5
-- The AI that stops on the track, when, and for how long.
local STOPPER, STOP_SHARE, STOP_S = 6, 0.55, 25
-- A session other than a race: its minutes when the weekend does not say;
-- each AI out of its box at its time, one after another, for an out lap and
-- three timed laps, then in; the player's own run, an out lap and three
-- timed laps (a single one in a one-lap qualifying).
local QUALI_MIN = 15
local AI_OUT_S, AI_GAP_S, RUN_LAPS = 10, 20, 4
-- A lap with more wheels off than this does not count, as in AC.
local WHEELS_OFF = 2
-- The app's hand-over control (`ac.ControlButton` in pitbox_referee.lua).
local HAND_OVER = 'Pit Box/Hand over'
toy.HAND_OVER = HAND_OVER

local function isRace(kind)
  return kind == 'race' or kind == 'sprint_race'
end

local DT = toy.DT

-- What the journal shows of an event, past its kind, car and times.
local function fields(e)
  local keys = {}
  for k, v in pairs(e) do
    if k ~= 'kind' and k ~= 'car' and k ~= 'lap' and k ~= 'session' and k ~= 'time_ms' and type(v) ~= 'table' then
      local shown = (type(v) == 'number' and v % 1 ~= 0) and string.format('%.1f', v) or tostring(v)
      keys[#keys + 1] = k .. '=' .. shown
    end
  end
  table.sort(keys)
  return table.concat(keys, ' ')
end

-- A race of `profile` (a file of `referee_profiles`) with the app's script at
-- `path` in the stand-in game, car 0 driven by `driver`. `race.step()` runs
-- one frame; `race.timeline` holds what happened, as the page lists it.
-- `opts`, all optional: the track's length and its pit lane's ends, as
-- shares of the lap (`track_m`, `lane_in`, `lane_out`: a real track's, on
-- the live bench); what the game kept between sessions (`stored`, `places`);
-- the weekend's sessions (`weekend`, each `{ kind, minutes, laps }`, the
-- kinds of the job) and the one run (`session`, 0-based), a lone race of the
-- profile's laps by default.
-- `carry`: the race of the session before, whose game goes on into this
-- one, as CSP keeps the app loaded from one session to the next.
function toy.race(path, stand_in, profile, driver, opts)
  opts = opts or {}
  local TRACK_M = opts.track_m or toy.TRACK_M
  local LANE_IN, LANE_OUT = opts.lane_in or toy.LANE_IN, opts.lane_out or toy.LANE_OUT
  local SessionType = stand_in.SessionType
  local weekend = opts.weekend or { { kind = 'race' } }
  local index = opts.session or 0
  local here = assert(weekend[index + 1], 'no session ' .. index)
  local s = toy.fitted(profile, here.laps)
  -- A race starts on the grid at the lights; any other session in the pits,
  -- open from its first second, over at its time.
  local racing = isRace(here.kind)
  local laps = racing and (here.laps or profile.race.laps) + (s.rolling_start and 1 or 0) or 0
  local endsAt = not racing and (here.minutes or QUALI_MIN) * 60000 or nil
  local n = profile.race.cars
  local cars = {}
  for i = 1, n do cars[i] = { fuel = START_FUEL, name = i == 1 and 'Player' or ('AI ' .. (i - 1)) } end
  -- Kept to switch the test mode on and off around each drawing of a window.
  -- The championship around the race is made up — the cars' points down
  -- the field, a touring scale with its lap led —: the page shows what the
  -- windows make of a table, not a season.
  -- The other sessions pay nothing here.
  local context = { cars = {}, pay = {} }
  local sessions, kinds = {}, {}
  for k, e in ipairs(weekend) do
    local race = isRace(e.kind)
    context.pay[k] = { places = {}, lap_led = race and 1 or 0 }
    kinds[k] = { e.kind, k }
    sessions[k] = {
      type = race and SessionType.Race or e.kind:find('qualifying') and SessionType.Qualify or SessionType.Practice,
      laps = k == index + 1 and laps or race and (e.laps or profile.race.laps) or 0,
    }
  end
  for i = 0, n - 1 do
    context.cars[i + 1] = { name = cars[i + 1].name, points = 60 - 6 * ((i + 3) % n), position = (i + 3) % n + 1 }
    for k, e in ipairs(weekend) do
      if isRace(e.kind) then context.pay[k].places[i + 1] = ({ 15, 12, 10, 8, 6, 5, 4, 3, 2, 1 })[i + 1] or 0 end
    end
  end
  local job = { sanctions = s, sessions = kinds, context = context }
  local w
  if opts.carry then
    -- The weekend's next session in the same game (`opts.carry`, the race
    -- before): the app keeps what it knows, and its job, read once at load.
    w, job = opts.carry.w, opts.carry.job
    w.nextSession(index, sessions, cars)
  else
    w = stand_in.game(path, job, {
      sessions = sessions,
      session = index,
      cars = cars,
      trackLengthM = TRACK_M,
      windows = true,
      stored = opts.stored,
      places = opts.places,
    })
  end

  local race = {
    w = w, job = job, s = s, n = n, laps = laps, profile = profile,
    racing = racing, kind = here.kind, ends_at = endsAt,
    track_m = TRACK_M, lane_in = LANE_IN, lane_out = LANE_OUT,
    timeline = {},
    -- When the player's lap count changed, for the screen's lap.
    lapsAt = { { t = 0, lap = 0 } },
    -- The penalties the player owes at the next passage, the stops made.
    dtPending = 0, sgPending = {}, stopsDone = 0,
    -- What the bench asked for (above), and the player's excursions in the
    -- race so far, as the app counts them against the warnings.
    ask = nil, offs = 0, gain = false, jump = false, excursions = 0,
    -- The race's start, as the app counts it: the lights, or the green that
    -- ends the formation lap — not the green after a safety car.
    raceStart = nil,
    -- The AI the app holds at a pace, by index.
    paced = {},
    -- The player fourth on the grid.
    grid = { 1, 2, 3, 0, 4, 5, 6, 7 },
    frames = 0,
    finished = false,
    -- Laps behind the safety car take nearly twice as long; a timed session
    -- ends with the lap each car is on.
    limit = racing and (laps + 12) * profile.race.lap_s / DT or (endsAt / 1000 + 3 * profile.race.lap_s) / DT,
  }
  local timeline = race.timeline
  local function add(kind, car, text)
    local last = timeline[#timeline]
    -- The same call to several cars at once: one row.
    if kind == 'call' and last and last.kind == 'call' and last.t == w.sim.currentSessionTime and last.text == text then
      last.cars[#last.cars + 1] = car
      return
    end
    timeline[#timeline + 1] =
      { t = w.sim.currentSessionTime, lap = w.cars[0].lapCount, kind = kind, cars = { car }, text = text }
  end
  race.add = add

  -- Each car's own pace, slower down the field. `m` tracks a car's state the
  -- game does not show.
  local m = {}
  race.m = m
  for slot, i in ipairs(race.grid) do
    if i < n then
      local c = w.cars[i]
      c.splinePosition = (TRACK_M - 10 - (slot - 1) * 8) / TRACK_M
      c.racePosition = slot
      if not racing then
        -- In its box, along the lane past the line; the AI out one by one.
        c.splinePosition = (8 + (slot - 1) * 12) / TRACK_M
        c.isInPit, c.isInPitlane = true, true
      end
      m[i] = {
        base = TRACK_M / (profile.race.lap_s * (1 + 0.006 * slot)),
        top = math.huge,
        armed = false,
        pit = nil,
        want = 0,
        hold = 0,
        lapStart = 0,
        drsShut = false,
        stopped = nil,
      }
      if not racing then
        m[i].pit, m[i].armed = 'box', true
        m[i].hold = i == 0 and math.huge or AI_OUT_S + (slot - 1) * AI_GAP_S
      end
    end
  end
  local stopperDone = false
  local formation = false

  -- From what the game holds already: a carried game's earlier sessions are
  -- not this one's.
  local seenCalls, seenMessages, seenEvents = #w.calls, #w.messages, #(w.journal and w.journal.events or {})
  local seenSaid = #(package.loaded.windows.said or {})
  local paced = race.paced
  local function absorb()
    for k = seenCalls + 1, #w.calls do
      local c = w.calls[k]
      local i, v = c.args[1], c.args[2]
      local name = c.name
      if name == 'setAITopSpeed' then
        m[i].top = v / 3.6
        local held = v < 1000
        if held ~= (paced[i] or false) then
          paced[i] = held
          add('call', i, held and 'held at the pace' or 'released')
        end
      elseif name == 'setAIPitStopRequest' then
        if v then
          m[i].want = m[i].want + 1
          add('call', i, 'called to the pit')
        end
      elseif name == 'setAIStopCounter' then
        m[i].hold = v
        add('call', i, string.format('held %.1f s at the box', v))
      elseif name == 'setCarDRS' then
        if not v and not m[i].drsShut then add('call', i, 'DRS shut') end
        if not v then m[i].drsShut, w.cars[i].drsActive = true, false end
      elseif name == 'overrideAIRequestedFuel' then
        m[i].request = v
        add('call', i, string.format('asks for %.1f L at its stop', v))
      elseif name == 'setAITimeToStart' then
        -- Seconds before the AI drives out of its box (a one-lap qualifying
        -- holds them all there).
        if m[i].pit == 'box' then m[i].hold = v end
        add('call', i, v >= 1e5 and 'held in its box' or string.format('out of its box in %.0f s', v))
      elseif name == 'setAILevel' then
        add('call', i, string.format('level %.2f', v))
      elseif name == 'setCarAutopilot' then
        race.autopilot = i == true
        add('call', 0, 'autopilot ' .. tostring(i))
      elseif name == 'setDriverName' then
        add('call', 0, 'renamed ' .. tostring(i))
      elseif name == 'setAISplineOffset' then
        -- Where the AI runs across the track, -1 to 1: two files at a
        -- rolling start; 0 gives it back its own line (`setFile` in the app).
        m[i].file = v ~= 0 and v or nil
      elseif name ~= 'allowCarDRS' and name ~= 'setVisible' then
        add('call', i, name .. ' ' .. tostring(v))
      end
    end
    seenCalls = #w.calls
    -- What the app said to the player, and when the game's banner showed
    -- it (race control closed): the app queues the banner, so it may come
    -- later than the message.
    local said = package.loaded.windows.said
    for k = seenSaid + 1, #said do
      local text = said[k].text
      add('message', 0, text)
      local sg = text:match('^Stop%-go (%d+) s: box')
      if sg then race.sgPending[#race.sgPending + 1] = tonumber(sg) end
    end
    for k = seenMessages + 1, #w.messages do
      add('banner', 0, w.messages[k])
    end
    seenSaid, seenMessages = #said, #w.messages
    local events = w.journal and w.journal.events or {}
    for k = seenEvents + 1, #events do
      local e = events[k]
      -- Either penalty is served by the player's next passage.
      if (e.kind == 'drive_through' or e.kind == 'stop_and_go') and e.car == 0 then race.dtPending = race.dtPending + 1 end
      if e.kind == 'race_start' and e.car == 0 then race.raceStart = w.sim.currentSessionTime end
      if e.kind == 'formation' then formation = true end
      if e.kind == 'green' and formation then race.raceStart, formation = e.time_ms, false end
      -- The pit lane of every car, and their start, say nothing a stop does not.
      if not ((e.kind == 'pit_lane' or e.kind == 'race_start') and e.car ~= 0) then
        add('event', e.car, e.kind .. ' ' .. fields(e))
      end
    end
    seenEvents = #events
  end

  -- A car under the flag stops on the line: kept at it, in the order they
  -- crossed it, as the game keeps them (a later one, stopped a little
  -- further, came out ahead: the result's gaps at +0.000).
  local function progress(i)
    local c = w.cars[i]
    if c.isRaceFinished and m[i].flagged then return c.lapCount + 1 - m[i].flagged * 1e-6 end
    return c.lapCount + c.splinePosition
  end
  race.progress = progress
  -- The nearest car ahead on the track, more than a car's length ahead;
  -- `racing`: ahead in the race too, as a car the player follows.
  function race.ahead(i, racing)
    local best, gap = nil, math.huge
    for j = 0, n - 1 do
      if j ~= i and not (racing and w.cars[j].racePosition > w.cars[i].racePosition) then
        local d = ((w.cars[j].splinePosition - w.cars[i].splinePosition) % 1) * TRACK_M
        if d > 3 and d < gap then best, gap = j, d end
      end
    end
    return best, gap
  end
  function race.anyHeld()
    for i = 1, n - 1 do
      if paced[i] then return true end
    end
    return false
  end

  -- When the player's own stop is due: in the window of a mandatory stop,
  -- else at 45 % of the race.
  local stop = s.mandatory_stop
  local count = stop and stop.count or 1
  function race.stopDue()
    if race.stopsDone >= count or not race.raceStart then return false end
    local share = (race.stopsDone + 0.5) / count
    if stop and stop.from_percent then
      local formation = s.rolling_start and 1 or 0
      local p = (w.cars[0].lapCount - formation) / (laps - formation) * 100
      return p >= stop.from_percent + share * (stop.to_percent - stop.from_percent)
    elseif stop then
      return w.sim.currentSessionTime - race.raceStart >= stop.from_ms + share * (stop.to_ms - stop.from_ms)
    end
    return w.cars[0].lapCount >= math.floor(laps * 0.45)
  end
  -- How long the player stays at the box: a stop-and-go's time, the rule's
  -- minimum, or a plain stop's.
  local function playerHold()
    if race.sgPending[1] then return table.remove(race.sgPending, 1) + 1 end
    if stop then return math.max(stop.min_ms / 1000 + 2, 4) end
    return 6
  end

  -- The player's speed in the pit lane: as their driver drives, unless the
  -- bench asked for this passage on the limiter or over the limit.
  local function laneKmh()
    local k = m[0]
    if k.limiter == nil then return driver.lane(race) end
    local limit = w.sim.speedLimitKmh > 0 and w.sim.speedLimitKmh or 80
    return k.limiter and limit or limit + 20
  end

  -- The player's jump start, asked for: a metre before the lights, or, at a
  -- rolling start, past the leader just before it gives the green.
  local function jumpStart(started)
    local c, k = w.cars[0], m[0]
    if not race.jump or k.jumped then return end
    if not s.rolling_start then
      if not started and w.sim.currentSessionTime > toy.START_MS - 500 then
        c.splinePosition, k.jumped = c.splinePosition + 1 / TRACK_M, true
      end
      return
    end
    local leader = w.cars[race.grid[1]]
    if m[race.grid[1]].armed and leader.lapCount == 0 and leader.splinePosition > 1 - 40 / TRACK_M then
      c.splinePosition, k.jumped = (leader.splinePosition + 6 / TRACK_M) % 1, true
    end
  end

  local lastLap = 0
  -- Car `i`'s speed this frame, in m/s: on the grid, over the line, in its
  -- box (served there), in the lane, stopped on the track, or at its pace.
  local function speedOf(i, c, k, started, over, now)
    local v = 0
    if not started then
      if i == 0 then c.splinePosition = c.splinePosition + driver.creep(race) / TRACK_M end
    elseif c.isRaceFinished then
      v = 0
    elseif k.pit == 'box' then
      -- Out of the pits in a timed session: the player when their driver
      -- goes, an AI at its time (`setAITimeToStart`); none once it is over.
      if not racing and i == 0 and driver.leave(race) then k.hold = 0 end
      if over then k.hold = math.huge end
      k.hold = k.hold - DT
      if k.hold <= 0 and not racing then
        c.isInPit, k.pit, k.lapStart, k.outLap, k.ran = false, 'out', now, true, true
      elseif k.hold <= 0 then
        -- The service: fuel and four new tyres; the player's compound changes.
        c.isInPit, k.pit = false, 'out'
        if i == 0 then
          c.fuel = c.fuel + REFUEL_L
          c.compoundIndex = c.compoundIndex + 1
        else
          c.fuel = math.max(c.fuel, k.request or c.fuel + 30)
        end
        for q = 0, 3 do c.wheels[q].tyreVirtualKM = 0 end
      end
    elseif k.pit then
      v = (i == 0 and laneKmh() or toy.LANE_KMH) / 3.6
    elseif k.stopped then
      k.stopped = k.stopped - DT
      if k.stopped <= 0 then k.stopped = false end
    else
      v = k.base
      -- A timed lap is never quite the one before.
      if not racing then v = v * (1 + 0.004 * math.sin(c.lapCount * 1.7 + i * 2.3)) end
      if i == 0 then
        v = driver.speed(race, v)
      else
        v = math.min(v, k.top)
      end
    end
    -- An AI stops on the track past half the race.
    if i == STOPPER and not stopperDone and not k.pit and race.raceStart and c.lapCount >= laps * STOP_SHARE
      and c.splinePosition > 0.6 then
      stopperDone, k.stopped, v = true, STOP_S, 0
    end
    return v
  end

  -- Car `i` over the line (a lap counts from the second crossing, the first
  -- being the start's — the trial in the game says whether AC counts so):
  -- its lap, the flag, into its box from the lane.
  local function crossLine(i, c, k, over, leaderDone)
    if k.armed then
      c.lapCount = c.lapCount + 1
      c.previousLapTimeMs = w.sim.currentSessionTime - k.lapStart
      -- The lap out of the pits never counts, nor one with wheels off.
      c.isLastLapValid = not (k.cut or k.outLap)
      if c.isLastLapValid and (c.bestLapTimeMs == 0 or c.previousLapTimeMs < c.bestLapTimeMs) then
        c.bestLapTimeMs = c.previousLapTimeMs
      end
      k.cut, k.outLap = false, false
      if not c.isRaceFinished and (over or racing and (leaderDone or c.lapCount >= laps)) then
        c.isRaceFinished = true
        race.flagged = (race.flagged or 0) + 1
        k.flagged = race.flagged
      end
    end
    k.armed, k.lapStart = true, w.sim.currentSessionTime
    if k.pit == 'in' then
      if i == 0 and k.through then
        k.pit, k.through = 'out', false
      else
        k.pit, c.isInPit, c.speedKmh = 'box', true, 0
        -- A run over: in the box until the player drives out again.
        if not racing then
          k.hold = math.huge
        elseif i == 0 then
          k.hold = playerHold()
        else
          k.hold = math.max(k.hold, 3)
        end
      end
    end
  end

  -- Into the pit lane: owing a penalty or its own stop due (the player,
  -- as its driver decides), called or low on fuel (an AI).
  local function enterLane(i, c, k)
    local go = false
    if i == 0 then c.isRequestingPitStop = false end
    if i == 0 then
      local ask = race.ask
      go = ask ~= nil or driver.pits(race)
      local stopping = not ask or ask.stop
      if ask then
        race.ask, k.limiter = nil, ask.lim
        -- Back in its box in a timed session: the scripted player goes out again.
        if not racing and ask.stop then k.ran = false end
      end
      -- Penalties and stops are a race's: a timed run only comes in.
      if racing and go and race.dtPending > 0 then
        race.dtPending = race.dtPending - 1
        k.through = not race.sgPending[1]
      elseif racing and go and stopping then
        race.stopsDone, k.speeding = race.stopsDone + 1, true
      end
      if ask then k.through = not ask.stop end
    elseif not racing then
      go = c.lapCount >= RUN_LAPS
    else
      go = k.want > 0 or c.fuel < 2 * TRACK_M / 1000 * BURN
      if go then
        k.want = math.max(0, k.want - 1)
        k.hold = 0
      end
    end
    -- At the lane's speed from the frame the app first sees the car in it.
    if go then
      k.pit, c.isInPitlane = 'in', true
      c.speedKmh = i == 0 and laneKmh() or toy.LANE_KMH
    end
  end

  -- The player on the track: the incidents its driver makes, the
  -- excursions asked for, counted as the app counts them.
  local function playerOff(c, k)
    driver.incidents(race)
    -- The excursions asked for, one frame out, one back on.
    if race.offs > 0 and not c.isInPitlane and not c.isRaceFinished then
      if k.offing then
        k.offing, race.offs = false, race.offs - 1
        -- A place gained, asked for: on again past the car ahead in the
        -- race, on this side of the line.
        if race.gain then
          race.gain = false
          local j, gap = race.ahead(0, true)
          local to = j and c.splinePosition + (gap + 10) / TRACK_M
          if to and to < 1 then c.splinePosition = to end
        end
      else
        c.wheelsOutside, k.offing = 4, true
      end
    end
    -- Counted as the app counts them: in a race, back on the track.
    local out = c.wheelsOutside >= 4
    if racing and k.wasOut and not out then race.excursions = race.excursions + 1 end
    k.wasOut = out
  end

  -- DRS: an AI close behind another opens it in the zone, unless shut.
  local function aiDrs(i, c, k, v)
    local inZone = c.splinePosition >= DRS_FROM and c.splinePosition < DRS_TO
    if not inZone then
      c.drsActive, k.drsShut = false, false
    elseif not c.drsActive and not k.drsShut and v > 0 then
      local _, gap = race.ahead(i)
      c.drsActive = gap / v < DRS_GAP_S
    end
  end

  function race.step()
    race.frames = race.frames + 1
    local now = w.sim.currentSessionTime
    local started = not racing or now >= toy.START_MS
    -- A timed session past its time: no one goes out, each lap the last.
    local over = not racing and now >= endsAt
    local leaderDone = false
    for i = 0, n - 1 do
      if w.cars[i].isRaceFinished then leaderDone = true end
    end

    -- A touch and an off last one frame: cleared before any car moves.
    for i = 0, n - 1 do
      w.cars[i].collidedWith, w.cars[i].wheelsOutside = -1, 0
    end
    for i = 0, n - 1 do
      local c, k = w.cars[i], m[i]
      if i == 0 then jumpStart(started) end
      local v = speedOf(i, c, k, started, over, now)

      local before = c.splinePosition
      local moved = v * DT
      c.splinePosition = (before + moved / TRACK_M) % 1
      c.speedKmh = v * 3.6
      c.fuel = math.max(0, c.fuel - moved / 1000 * BURN)
      for q = 0, 3 do c.wheels[q].tyreVirtualKM = c.wheels[q].tyreVirtualKM + moved / 1000 end

      if before > 0.9 and c.splinePosition < 0.1 then crossLine(i, c, k, over, leaderDone) end
      if k.pit == 'out' and c.splinePosition >= LANE_OUT and c.splinePosition < 0.5 then
        k.pit, c.isInPitlane, k.speeding, k.limiter = nil, false, false, nil
      end
      if not k.pit and not c.isRaceFinished and before < LANE_IN and c.splinePosition >= LANE_IN then
        enterLane(i, c, k)
      end

      if i == 0 and started then playerOff(c, k) end
      -- A cut, as the game counts one: once a lap.
      if c.wheelsOutside > WHEELS_OFF and not k.cut then k.cut, c.lapCutsCount = true, c.lapCutsCount + 1 end

      if i ~= 0 then aiDrs(i, c, k, v) end
    end

    -- The order: laps and progress, the finished first in their order; in
    -- a timed session, the best laps, the cars without one after.
    local order = {}
    for i = 0, n - 1 do order[#order + 1] = i end
    if racing then
      table.sort(order, function(a, b) return progress(a) > progress(b) end)
    else
      local function best(i) return w.cars[i].bestLapTimeMs > 0 and w.cars[i].bestLapTimeMs or math.huge end
      table.sort(order, function(a, b) return best(a) < best(b) or best(a) == best(b) and a < b end)
    end
    for p, i in ipairs(order) do w.cars[i].racePosition = p end

    w.sim.isSessionStarted = started
    -- What CSP says of a timed session: the time left, at most nothing.
    if not racing then w.sim.sessionTimeLeft = math.max(0, endsAt - now) end
    -- Once a stop, a second in: a press is an edge, and the app offers the
    -- hand-over once the car is at its box.
    local k0 = m[0]
    if k0.pit ~= 'box' then k0.boxFrames = 0 else k0.boxFrames = (k0.boxFrames or 0) + 1 end
    if k0.boxFrames == 10 and driver.handOver and driver.handOver(race) then w.pressed[HAND_OVER] = true end
    script.update(DT)
    -- A press lasts the frame it is made in.
    w.pressed = {}
    w.sim.currentSessionTime = w.sim.currentSessionTime + DT * 1000
    absorb()
    if w.cars[0].lapCount ~= lastLap then
      lastLap = w.cars[0].lapCount
      race.lapsAt[#race.lapsAt + 1] = { t = w.sim.currentSessionTime, lap = lastLap }
    end
    -- Every car past the flag; in a timed session over, or in its box.
    local finished = true
    for i = 0, n - 1 do
      local done = w.cars[i].isRaceFinished or not racing and m[i].pit == 'box' and w.sim.currentSessionTime >= endsAt
      if not done then finished = false end
    end
    race.finished = finished
    return finished
  end

  -- The race's end in the timeline, and the journal as the page shows it.
  function race.close()
    add('end', 0, race.finished and (racing and 'race over' or 'session over') or 'time out: the race did not finish')
    local journal = {}
    for k, e in ipairs(w.journal and w.journal.events or {}) do
      journal[k] = { t = e.time_ms, lap = e.lap, car = e.car, kind = e.kind, reason = e.reason }
    end
    return journal
  end

  return race
end

-- The profile's sanctions for a race of `laps` laps: its minutes — the stop
-- window, the driving times — were brought to a race of its own laps
-- (referee_profiles); a longer or shorter race keeps their share of it, as
-- Pit Box brings them to the race it launches (`Sanctions::fit`, DISC§6.1).
-- The profile itself is left as it is.
function toy.fitted(profile, laps)
  local s = profile.sanctions
  local share = (laps or profile.race.laps) / profile.race.laps
  if share == 1 then return s end
  local copy = {}
  for k, v in pairs(s) do copy[k] = v end
  local function scaled(t, keys)
    if not t then return nil end
    local c = {}
    for k, v in pairs(t) do c[k] = v end
    for _, k in ipairs(keys) do
      if c[k] then c[k] = math.floor(c[k] * share + 0.5) end
    end
    return c
  end
  copy.mandatory_stop = scaled(s.mandatory_stop, { 'from_ms', 'to_ms' })
  copy.driving = scaled(s.driving, { 'max_stint_ms', 'max_continuous_ms', 'min_driver_ms', 'max_driver_ms' })
  return copy
end

-- The player's pace while the app holds the AI: behind the car ahead in the
-- race, as the app asks, the pace itself when leading the queue; and the
-- green taken early at a rolling start. `v` otherwise. What the autopilot
-- of the live bench does too.
function toy.follow(race, v)
  if not race.anyHeld() then return v end
  local _, gap = race.ahead(0, true)
  local info = package.loaded.pacing.info(race.w.cars[0])
  local pace = info and info.target or 90
  -- Under the virtual one, the pace where they are: closing up is a fault.
  if info and info.kind == 'virtual' then return math.min(v, pace / 3.6) end
  v = (pace + (gap < math.huge and math.max(-pace / 3, math.min(pace * 4 / 9, (gap - 15) * 0.5)) or 0)) / 3.6
  local leader = race.w.cars[race.grid[1]]
  if race.s.rolling_start and leader.lapCount == 0 and leader.splinePosition > 0.985 then v = 150 / 3.6 end
  return v
end

-- The player's car called in by the app (`setAIPitStopRequest`, a
-- teammate's stint ending on autopilot): taken, once.
function toy.called(race)
  local k = race.m[0]
  if k.want <= 0 then return false end
  k.want = k.want - 1
  return true
end

-- The player's run in a timed session is over: an out lap and the timed
-- laps, a single one in a one-lap qualifying.
function toy.runDone(race)
  return race.w.cars[0].lapCount >= (race.kind == 'one_lap_qualifying' and 2 or RUN_LAPS)
end

-- The scripted player, each step tripping one rule when its profile has it:
-- a metre forward before the lights of a standing start, four wheels off at
-- mid-lap on racing laps 2 to 5, a touch with the car ahead on lap 3, the
-- pit lane at 95 km/h on its own stop.
local PLAYER = {
  creep_m = 1,
  offs = { [2] = true, [3] = true, [4] = true, [5] = true },
  contact_lap = 3,
  lane_kmh = 95,
}
toy.scripted = {
  creep = function(race)
    local k = race.m[0]
    if not race.s.rolling_start and race.w.sim.currentSessionTime > toy.START_MS - 500 and not k.crept then
      k.crept = true
      return PLAYER.creep_m
    end
    return 0
  end,
  speed = toy.follow,
  lane = function(race)
    return race.m[0].speeding and PLAYER.lane_kmh or toy.LANE_KMH
  end,
  -- Owing a penalty, or its own stop due, or called in by the app (a
  -- teammate's stint ending); in a timed session, its run done. Told to
  -- serve none (`noServe`), it stays out while it owes one: any passage
  -- through the lane would serve it.
  pits = function(race)
    if not race.racing then return toy.runDone(race) end
    if race.noServe and race.dtPending > 0 then return false end
    return race.dtPending > 0 or race.stopDue() or toy.called(race)
  end,
  -- At every stop of a crew: hands over, or takes the wheel back.
  handOver = function() return true end,
  -- Out of the pits three seconds in, once.
  leave = function(race)
    return not race.m[0].ran and race.w.sim.currentSessionTime >= 3000
  end,
  incidents = function(race)
    local w, k = race.w, race.m[0]
    local c = w.cars[0]
    local racing = c.lapCount - (race.s.rolling_start and 1 or 0)
    if PLAYER.offs[racing] and c.splinePosition > 0.5 and c.splinePosition < 0.505 then
      c.wheelsOutside = 4
    end
    if racing == PLAYER.contact_lap and not k.touched and c.splinePosition > 0.3 then
      local j = race.ahead(0)
      k.touched = true
      c.collidedWith, c.collisionDepth = j + 1, 0.05
      w.cars[j].collidedWith, w.cars[j].collisionDepth = 1, 0.05
    end
  end,
}

-- A Lua value as JSON: lists are the tables with a first element, or none.
function toy.json(v)
  local t = type(v)
  if t == 'nil' then return 'null' end
  if t == 'boolean' then return tostring(v) end
  if t == 'number' then return v % 1 == 0 and string.format('%d', v) or string.format('%.3f', v) end
  if t == 'string' then
    -- `<` escaped too: no `</script>` can end a page's script early.
    return '"' .. (v:gsub('[%c"\\<]', function(c) return string.format('\\u%04x', c:byte()) end)) .. '"'
  end
  local parts = {}
  if v[1] ~= nil or next(v) == nil then
    for k, x in ipairs(v) do parts[k] = toy.json(x) end
    return '[' .. table.concat(parts, ',') .. ']'
  end
  for k, x in pairs(v) do parts[#parts + 1] = toy.json(tostring(k)) .. ':' .. toy.json(x) end
  return '{' .. table.concat(parts, ',') .. '}'
end

return toy
