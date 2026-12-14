-- A simulated race for the Pit Box app (src-tauri/resources/csp/pitbox_referee):
-- the app's script runs a whole race in the stand-in game of referee-game.lua,
-- once per profile of the built-in rulesets, and the timeline of what it did
-- is written as one HTML page that replays it: the messages the player sees,
-- when, and whether one comes before the last one left the screen; what each
-- of the app's windows draws, recorded from the script itself; the journal;
-- what the app asked of the game.
--
-- The cars are a toy: steady speeds, no acceleration, a pit lane at the
-- line, the AI doing what the app asks at once. The race only exercises the
-- app's decisions and their timing: whether the game obeys them is for the
-- trial in the game. The player follows a script meant to trip each rule
-- once (`PLAYER` below).
--
-- Run by `npm run referee:race` (scripts/referee-race.mjs):
--   luajit scripts/referee-race.lua <pitbox_referee.lua> <profiles dir> <out.html> <profile id>...

local SCRIPT, DIR, OUT = arg[1], arg[2], arg[3]
local IDS = { select(4, ...) }
local stand_in = dofile((arg[0]:match('^(.*[/\\])') or '') .. 'referee-game.lua')
local SessionType = stand_in.SessionType

-- The app's windows, as its manifest declares them: the page draws each at
-- its size, with what its function really draws (`drawn` below); those the
-- app opens itself (DISC§6.5) where and when it opens them.
local WINDOWS = stand_in.manifestWindows(SCRIPT)

local TRACK_M = 4000
local DT = 0.1
-- The pit lane: in at the end of the lap, the box on the line, out after it.
local LANE_IN, LANE_OUT = 0.95, 0.05
local LANE_KMH = 78
-- Litres burnt by km, and fuel at the start.
local BURN = 0.5
local START_FUEL = 30
-- A DRS zone, as a share of the lap; an AI opens DRS there within this gap.
local DRS_FROM, DRS_TO, DRS_GAP_S = 0.10, 0.25, 1.5
-- How long the game shows a message (`ac.setMessage(…, 6)` in the app).
local MESSAGE_S = 6

-- The player's script, each step tripping one rule when its profile has it.
local PLAYER = {
  -- A standing start: a metre forward before the lights.
  creep_m = 1,
  -- Four wheels off at mid-lap on these racing laps.
  offs = { [2] = true, [3] = true, [4] = true, [5] = true },
  -- A touch with the car ahead on this racing lap.
  contact_lap = 3,
  -- The pit lane taken this fast, the fuel and tyres the stop gives.
  lane_kmh = 95,
  refuel_l = 10,
}
-- The AI that stops on the track, when, and for how long.
local STOPPER, STOP_SHARE, STOP_S = 6, 0.55, 25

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

local function run(profile)
  local s = profile.sanctions
  local laps = profile.race.laps + (s.rolling_start and 1 or 0)
  local n = profile.race.cars
  local cars = {}
  for i = 1, n do cars[i] = { fuel = START_FUEL, name = i == 1 and 'Player' or ('AI ' .. (i - 1)) } end
  -- Kept to switch the test mode on and off around each drawing of a window.
  -- The championship around the race is made up — the cars' points down
  -- the field, a touring scale with its lap led —: the page shows what the
  -- windows make of a table, not a season.
  local context = { cars = {}, pay = { { places = {}, lap_led = 1 } } }
  for i = 0, n - 1 do
    context.cars[i + 1] = { name = cars[i + 1].name, points = 60 - 6 * ((i + 3) % n), position = (i + 3) % n + 1 }
    context.pay[1].places[i + 1] = ({ 15, 12, 10, 8, 6, 5, 4, 3, 2, 1 })[i + 1] or 0
  end
  local job = { sanctions = s, sessions = { { 'race', 1 } }, context = context }
  local w = stand_in.game(SCRIPT, job, {
    sessions = { { type = SessionType.Race, laps = laps } },
    cars = cars,
    trackLengthM = TRACK_M,
    windows = true,
  })
  -- What each window draws, out of the test mode and in it: its items each
  -- time they change. Any `ui` call the page cannot draw yet is kept by
  -- name, so a window never looks emptier than it is.
  local shots = {}
  for k in ipairs(WINDOWS) do shots[k] = { release = {}, test = {}, last = {} } end
  local function drawn(fn, test)
    job.test = test or nil
    local items = stand_in.draw(fn)
    job.test = nil
    return items
  end
  -- Every half second of the race: drawing every window each frame of a
  -- whole race, twice, made the page minutes long to build. A window the
  -- app opened is drawn only while open, and once: the test mode changes
  -- nothing in it.
  local SNAPSHOT_EVERY = 5
  local frames = 0
  local function snapshot()
    frames = frames + 1
    if frames % SNAPSHOT_EVERY ~= 1 then return end
    for k, win in ipairs(WINDOWS) do
      local place = w.windows[win.id]
      local own = nil
      for mode, test in pairs({ release = false, test = true }) do
        local items
        if place then
          own = own or (place.open and drawn(win.fn, false) or {})
          items = own
        else
          items = drawn(win.fn, test)
        end
        local key = {}
        for j, item in ipairs(items) do key[j] = table.concat(item, ':') end
        if place then
          key[#key + 1] = string.format('%s %d %d %d %d', tostring(place.open), place.x, place.y, place.w, place.h)
        end
        key = table.concat(key, '\n')
        if key ~= shots[k].last[mode] then
          shots[k].last[mode] = key
          local list = shots[k][mode]
          list[#list + 1] = {
            t = w.sim.currentSessionTime,
            items = items,
            open = place and place.open,
            x = place and place.x, y = place and place.y, w = place and place.w, h = place and place.h,
          }
        end
      end
    end
  end

  local timeline = {}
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

  -- The toy: each car's own pace, slower down the field; the player fourth
  -- on the grid. `m` tracks a car's state the game does not show.
  local grid = { 1, 2, 3, 0, 4, 5, 6, 7 }
  local m = {}
  for slot, i in ipairs(grid) do
    if i < n then
      local c = w.cars[i]
      c.splinePosition = (TRACK_M - 10 - (slot - 1) * 8) / TRACK_M
      c.racePosition = slot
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
    end
  end
  local player = m[0]
  local stopsDone, dtPending, sgPending = 0, 0, {}
  -- The race's start, as the app counts it: the lights, or the green that
  -- ends the formation lap — not the green after a safety car.
  local raceStart, formation = nil, false
  local finished = false
  local stopperDone = false

  local seenCalls, seenMessages, seenSaid, seenEvents = 0, 0, 0, 0
  local paced = {}
  local lastMessage = -math.huge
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
      elseif name == 'setCarPenalty' then
        -- `MandatoryPits`: the player's next passage serves it.
        dtPending = dtPending + 1
        add('call', 0, 'pit penalty given by the game')
      elseif name == 'setCarDRS' then
        if not v and not m[i].drsShut then add('call', i, 'DRS shut') end
        if not v then m[i].drsShut, w.cars[i].drsActive = true, false end
      elseif name == 'overrideAIRequestedFuel' then
        m[i].request = v
        add('call', i, string.format('asks for %.1f L at its stop', v))
      elseif name == 'setAILevel' then
        add('call', i, string.format('level %.2f', v))
      elseif name == 'setCarAutopilot' then
        add('call', 0, 'autopilot ' .. tostring(i))
      elseif name == 'setDriverName' then
        add('call', 0, 'renamed ' .. tostring(i))
      elseif name ~= 'allowCarDRS' and name ~= 'setAISplineOffset' and name ~= 'setVisible' then
        add('call', i, name .. ' ' .. tostring(v))
      end
    end
    seenCalls = #w.calls
    -- What the app said to the player: on its race control window, or in
    -- the game's banner when that window is closed.
    local said = package.loaded.windows.said
    for k = seenSaid + 1, #said do
      local text = said[k].text
      local t = w.sim.currentSessionTime
      add('message', 0, text)
      if w.messages[seenMessages + 1] == text then
        seenMessages = seenMessages + 1
        timeline[#timeline].banner = true
        -- Over a banner still on the screen: the game shows one at a time.
        if t - lastMessage < MESSAGE_S * 1000 then timeline[#timeline].overlap = (t - lastMessage) / 1000 end
        lastMessage = t
      end
      local sg = text:match('^Stop%-and%-go: stop (%d+) s')
      if sg then sgPending[#sgPending + 1] = tonumber(sg) end
    end
    seenSaid, seenMessages = #said, #w.messages
    local events = w.journal and w.journal.events or {}
    for k = seenEvents + 1, #events do
      local e = events[k]
      if e.kind == 'race_start' and e.car == 0 then raceStart = w.sim.currentSessionTime end
      if e.kind == 'formation' then formation = true end
      if e.kind == 'green' and formation then raceStart, formation = e.time_ms, false end
      -- The pit lane of every car, and their start, say nothing a stop does not.
      if not ((e.kind == 'pit_lane' or e.kind == 'race_start') and e.car ~= 0) then
        add('event', e.car, e.kind .. ' ' .. fields(e))
      end
    end
    seenEvents = #events
  end

  local function progress(i)
    return w.cars[i].lapCount + w.cars[i].splinePosition
  end
  -- The nearest car ahead on the track, more than a car's length ahead;
  -- `racing`: ahead in the race too, as a car the player follows.
  local function ahead(i, racing)
    local best, gap = nil, math.huge
    for j = 0, n - 1 do
      if j ~= i and not (racing and w.cars[j].racePosition > w.cars[i].racePosition) then
        local d = ((w.cars[j].splinePosition - w.cars[i].splinePosition) % 1) * TRACK_M
        if d > 3 and d < gap then best, gap = j, d end
      end
    end
    return best, gap
  end
  local function anyHeld()
    for i = 1, n - 1 do
      if paced[i] then return true end
    end
    return false
  end

  -- When the player stops of their own: in the window of a mandatory stop,
  -- else at 45 % of the race, and as long as the rule wants.
  local stop = s.mandatory_stop
  local count = stop and stop.count or 1
  local function playerStopDue()
    if stopsDone >= count or not raceStart then return false end
    local share = (stopsDone + 0.5) / count
    if stop and stop.from_percent then
      local p = (w.cars[0].lapCount - (s.rolling_start and 1 or 0)) / profile.race.laps * 100
      return p >= stop.from_percent + share * (stop.to_percent - stop.from_percent)
    elseif stop then
      return w.sim.currentSessionTime - raceStart >= stop.from_ms + share * (stop.to_ms - stop.from_ms)
    end
    return w.cars[0].lapCount >= math.floor(laps * 0.45)
  end
  local function playerHold()
    if sgPending[1] then return table.remove(sgPending, 1) + 1 end
    if stop then return math.max(stop.min_ms / 1000 + 2, 4) end
    return 6
  end

  -- Two seconds on the grid, then the lights.
  local frames = 0
  -- When the player's lap count changed, for the screen's lap.
  local lapsAt, lastLap = { { t = 0, lap = 0 } }, 0
  -- Laps behind the safety car take nearly twice as long.
  local limit = (laps + 12) * profile.race.lap_s / DT
  while not finished and frames < limit do
    frames = frames + 1
    local started = w.sim.currentSessionTime >= 2000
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
      local v = 0
      if not started then
        -- The player creeps forward before the lights.
        if i == 0 and not s.rolling_start and w.sim.currentSessionTime > 1500 and not k.crept then
          k.crept = true
          c.splinePosition = c.splinePosition + PLAYER.creep_m / TRACK_M
        end
      elseif c.isRaceFinished then
        v = 0
      elseif k.pit == 'box' then
        k.hold = k.hold - DT
        if k.hold <= 0 then
          -- The service: fuel and four new tyres; the player's compound changes.
          c.isInPit, k.pit = false, 'out'
          if i == 0 then
            c.fuel = c.fuel + PLAYER.refuel_l
            c.compoundIndex = c.compoundIndex + 1
          else
            c.fuel = math.max(c.fuel, k.request or c.fuel + 30)
          end
          for q = 0, 3 do c.wheels[q].tyreVirtualKM = 0 end
        end
      elseif k.pit then
        v = (i == 0 and k.speeding and PLAYER.lane_kmh or LANE_KMH) / 3.6
      elseif k.stopped then
        k.stopped = k.stopped - DT
        if k.stopped <= 0 then k.stopped = false end
      else
        v = k.base
        if i == 0 then
          -- The player keeps the pace while the AI are held, behind the car
          -- ahead, as the app asks; and takes the green early at a rolling start.
          if anyHeld() then
            -- Leading the queue, nobody to close on: the pace itself.
            local _, gap = ahead(0, true)
            v = (90 + (gap < math.huge and math.max(-30, math.min(40, (gap - 15) * 0.5)) or 0)) / 3.6
            local leader = w.cars[grid[1]]
            if s.rolling_start and leader.lapCount == 0 and leader.splinePosition > 0.985 then v = 150 / 3.6 end
          end
        else
          v = math.min(v, k.top)
        end
      end
      -- An AI stops on the track past half the race.
      if i == STOPPER and not stopperDone and not k.pit and raceStart and c.lapCount >= laps * STOP_SHARE
        and c.splinePosition > 0.6 then
        stopperDone, k.stopped, v = true, STOP_S, 0
      end

      local before = c.splinePosition
      local moved = v * DT
      c.splinePosition = (before + moved / TRACK_M) % 1
      c.speedKmh = v * 3.6
      c.fuel = math.max(0, c.fuel - moved / 1000 * BURN)
      for q = 0, 3 do c.wheels[q].tyreVirtualKM = c.wheels[q].tyreVirtualKM + moved / 1000 end

      -- The line: a lap counts from the second crossing, the first being
      -- the start's (the trial in the game says whether AC counts so).
      if before > 0.9 and c.splinePosition < 0.1 then
        if k.armed then
          c.lapCount = c.lapCount + 1
          c.previousLapTimeMs = w.sim.currentSessionTime - k.lapStart
          if leaderDone or c.lapCount >= laps then c.isRaceFinished = true end
        end
        k.armed, k.lapStart = true, w.sim.currentSessionTime
        if k.pit == 'in' then
          if i == 0 and k.through then
            k.pit, k.through = 'out', false
          else
            k.pit, c.isInPit, c.speedKmh = 'box', true, 0
            if i == 0 then
              k.hold = playerHold()
            else
              k.hold = math.max(k.hold, 3)
            end
          end
        end
      end
      if k.pit == 'out' and c.splinePosition >= LANE_OUT and c.splinePosition < 0.5 then
        k.pit, c.isInPitlane, k.speeding = nil, false, false
      end
      -- Into the pit lane: called, owing a penalty, its own stop due, or low.
      if not k.pit and not c.isRaceFinished and before < LANE_IN and c.splinePosition >= LANE_IN then
        local go = false
        if i == 0 then
          if dtPending > 0 then
            dtPending, go = dtPending - 1, true
            k.through = not sgPending[1]
          elseif playerStopDue() then
            stopsDone, go, k.speeding = stopsDone + 1, true, true
          end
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
          c.speedKmh = i == 0 and k.speeding and PLAYER.lane_kmh or LANE_KMH
        end
      end

      -- The player's offs and the touch.
      local racing = c.lapCount - (s.rolling_start and 1 or 0)
      if i == 0 and started and PLAYER.offs[racing] and c.splinePosition > 0.5 and c.splinePosition < 0.505 then
        c.wheelsOutside = 4
      end
      if i == 0 and racing == PLAYER.contact_lap and not k.touched and c.splinePosition > 0.3 then
        local j = ahead(0)
        k.touched = true
        c.collidedWith, c.collisionDepth = j + 1, 0.05
        w.cars[j].collidedWith, w.cars[j].collisionDepth = 1, 0.05
      end

      -- DRS: an AI close behind another opens it in the zone, unless shut.
      if i ~= 0 then
        local inZone = c.splinePosition >= DRS_FROM and c.splinePosition < DRS_TO
        if not inZone then
          c.drsActive, k.drsShut = false, false
        elseif not c.drsActive and not k.drsShut and v > 0 then
          local _, gap = ahead(i)
          c.drsActive = gap / v < DRS_GAP_S
        end
      end
    end

    -- The order: laps and progress, the finished first in their order.
    local order = {}
    for i = 0, n - 1 do order[#order + 1] = i end
    table.sort(order, function(a, b) return progress(a) > progress(b) end)
    for p, i in ipairs(order) do w.cars[i].racePosition = p end

    w.sim.isSessionStarted = started
    script.update(DT)
    w.sim.currentSessionTime = w.sim.currentSessionTime + DT * 1000
    absorb()
    snapshot()
    if w.cars[0].lapCount ~= lastLap then
      lastLap = w.cars[0].lapCount
      lapsAt[#lapsAt + 1] = { t = w.sim.currentSessionTime, lap = lastLap }
    end
    finished = true
    for i = 0, n - 1 do
      if not w.cars[i].isRaceFinished then finished = false end
    end
  end
  add('end', 0, finished and 'race over' or 'time out: the race did not finish')
  local journal = {}
  for k, e in ipairs(w.journal and w.journal.events or {}) do
    journal[k] = { t = e.time_ms, lap = e.lap, car = e.car, kind = e.kind, reason = e.reason }
  end
  local windows = {}
  for k, win in ipairs(WINDOWS) do
    windows[k] = {
      name = win.title, w = win.w, h = win.h, release = shots[k].release, test = shots[k].test,
      own = w.windows[win.id] ~= nil,
    }
  end
  return { rows = timeline, journal = journal, laps = lapsAt, windows = windows, duration = w.sim.currentSessionTime }
end

-- A Lua value as JSON, for the page's data: lists are the tables with a
-- first element, or none at all.
local function json(v)
  local t = type(v)
  if t == 'nil' then return 'null' end
  if t == 'boolean' then return tostring(v) end
  if t == 'number' then return v % 1 == 0 and string.format('%d', v) or string.format('%.3f', v) end
  if t == 'string' then
    -- `<` escaped too: no `</script>` can end the page's script early.
    return '"' .. (v:gsub('[%c"\\<]', function(c) return string.format('\\u%04x', c:byte()) end)) .. '"'
  end
  local parts = {}
  if v[1] ~= nil or next(v) == nil then
    for k, x in ipairs(v) do parts[k] = json(x) end
    return '[' .. table.concat(parts, ',') .. ']'
  end
  for k, x in pairs(v) do parts[#parts + 1] = json(tostring(k)) .. ':' .. json(x) end
  return '{' .. table.concat(parts, ',') .. '}'
end

local data, failed = {}, 0
for _, id in ipairs(IDS) do
  local p = dofile(DIR .. '/' .. id .. '.lua')
  local ok, race = pcall(run, p)
  if not ok then
    failed = failed + 1
    print(('referee race %s: %s'):format(p.id, race))
    race = { failure = tostring(race) }
  end
  for _, row in ipairs(race.rows or {}) do
    local names = {}
    for k, car in ipairs(row.cars) do names[k] = car == 0 and 'player' or tostring(car) end
    row.who = row.cars[1] == 0 and #row.cars == 1 and 'player' or ('AI ' .. table.concat(names, ', '))
    row.cars = nil
  end
  race.id, race.rulesets, race.rules = p.id, p.rulesets, p.rules
  data[#data + 1] = race
end

-- The page: a profile chosen, its race replayed on a mock of the game's
-- screen — the banner, the race's state, the app's window in test mode —
-- and its timeline below. The look of CSP's banner is approached, not copied.
local PAGE = [==[<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">
<title>Pit Box referee — the in-game display, replayed</title>
<style>
body{font:14px/1.45 system-ui,sans-serif;margin:0;background:#111;color:#ddd}
main{max-width:1060px;margin:auto;padding:20px}
h1{font-size:20px;margin:0 0 6px}.muted{color:#888}.small{font-size:12px}
select,button{font:inherit;background:#222;color:#ddd;border:1px solid #444;border-radius:4px;padding:3px 8px}
button{cursor:pointer}button:hover{border-color:#888}
.bar{display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin:10px 0}
#seek{flex:1;min-width:200px}
.chip{background:#222;padding:3px 8px;border-radius:3px;font-variant-numeric:tabular-nums}
.chip.sc{background:#d9b72b;color:#111;font-weight:600}
/* The game's screen, at 1920×1080 and scaled to the page: the app's windows
   and the banner at their size on a full HD screen. */
.screen{position:relative;aspect-ratio:16/9;background:linear-gradient(#3b5a74,#24313d 45%,#2c2f33 46%,#1d1f22);
  border-radius:6px;overflow:hidden}
.stage{position:absolute;left:0;top:0;width:1920px;height:1080px;transform-origin:0 0;
  font-family:"Segoe UI",system-ui,sans-serif}
/* Not yet seen in the game: approached. */
.banner{position:absolute;top:54px;left:50%;transform:translateX(-50%);min-width:560px;max-width:1200px;
  background:rgba(25,25,25,.88);border-radius:4px;padding:12px 24px;box-shadow:0 2px 10px rgba(0,0,0,.5)}
.banner b{display:block;color:#fff;font-size:17px;letter-spacing:.04em}
.banner span{color:#e9e9e9;font-size:20px}.banner i{display:block;color:#ff9b8b;font-size:15px;margin-top:2px}
/* A CSP app window, from a capture in the game (CSP, 2026-12-10): one warm
   dark grey, no title bar of its own, white Segoe UI text. */
.cspwin{position:absolute;background:rgb(48,48,42);color:#fff;overflow:hidden;border-radius:2px}
.cspwin .head{position:relative;height:22px;padding-left:28px;font-size:13px;line-height:20px;cursor:move;user-select:none}
.cspwin .head::before{content:"";position:absolute;left:12px;top:5px;width:14px;height:9px;
  background:linear-gradient(135deg,transparent 30%,#fff 30% 50%,transparent 50% 62%,#f1151f 62% 85%,transparent 85%)}
.cspwin .ctl{position:absolute;right:6px;top:0;color:#ddd;font-size:12px;display:flex}
.cspwin .ctl span{padding:0 7px;cursor:pointer}.cspwin .ctl span:hover{background:rgb(74,74,66);color:#fff}
.cspwin .body{padding:7px 23px;font-size:14.4px;line-height:18.5px;white-space:pre}
.cspwin .btn{display:inline-block;background:rgb(74,74,66);padding:1px 8px;margin:2px 0}
.cspwin .other{color:#e8c33b;font-style:italic}
/* The app's own windows (DISC§6.5): no background of the game's, every
   rectangle and text where the script draws it. */
.pbwin{position:absolute;overflow:hidden;cursor:move;user-select:none}.pbwin div{position:absolute;white-space:pre;line-height:1.2}
.banner{z-index:900}
/* The game's app bar: a red strip at the right edge, the apps' list opening at
   the pointer. Only Pit Box's apps are in it. */
.appbar{position:absolute;right:0;top:50%;transform:translateY(-50%);z-index:1000;display:flex;align-items:stretch}
.appbar .hot{width:36px}.appbar .strip{width:8px;min-height:420px;background:#c4161c}
.appbar .list{display:none;background:rgba(20,20,20,.94);padding:10px 0;min-width:320px}
.appbar:hover .list{display:block}
.app{display:flex;gap:12px;align-items:center;padding:9px 18px;font-size:20px;color:#fff;cursor:pointer}
.app::before{content:"";flex:none;width:12px;height:12px;border:2px solid #c4161c}
.app.on::before{background:#c4161c}.app.off{color:#777;cursor:default}.app:hover:not(.off){background:#333}
.app.reset{margin-top:6px;border-top:1px solid #444;color:#bbb}.app.reset::before{display:none}
table{border-collapse:collapse;width:100%;margin-top:12px}
td{padding:2px 8px;border-bottom:1px solid #222;vertical-align:top;cursor:pointer}
td.t{font-variant-numeric:tabular-nums;color:#999;white-space:nowrap}
tr.call td.x{color:#7aa7d9}tr.event td.x{color:#999}tr.message td.x{color:#fff}tr.end td.x{color:#888;font-style:italic}
tr.now td{background:#2a2614}.over{color:#ff7b6b;margin-left:8px}
body.player tr.call,body.player tr.event{display:none}
ul{margin:4px 0;padding-left:18px}
</style></head><body><main>
<h1>Pit Box referee — the in-game display, replayed</h1>
<p class="muted small">The app's script runs a toy race of 8 cars outside the game, for each profile of the built-in
rulesets (docs/essais-championnats/README.md): the player starts early, goes off four times, touches a car, stops once
too fast in the pit lane; an AI stops on the track past half the race. It shows what the app decides and when — not what
the game does with it. The app's windows show what its script really draws, at their size on a 1920×1080 screen, in
the look of a CSP window taken from a capture in the game; the windows the app opens itself (race control, qualifying,
championship, pit board, pit stop) in Pit Box's look, where its default layout puts them, while they are open, around a
made-up championship table. Text is measured here by the browser, in the game by DirectWrite: widths may differ a little. The red strip at the right
edge of the screen is the game's app bar: point at it for Pit Box's apps, click one to close or reopen it. A window moves
by its title bar (Pit Box's own, which have none, by any point); the others fold and close by their buttons.
The game's banner shows only what the race control window could not: closed, it falls back on the banner. Its look is
approached, and whether CSP replaces a banner or queues the next one is to see there: both are here.</p>
<div class="bar"><select id="profile"></select></div>
<div id="about" class="small"></div>
<div class="bar">
  <button id="play">Play</button>
  <select id="speed"><option value="1">×1</option><option value="2">×2</option><option value="5">×5</option><option value="10" selected>×10</option><option value="30">×30</option><option value="60">×60</option></select>
  <button id="prev">◀ message</button><button id="next">message ▶</button>
  <input id="seek" type="range" min="0" step="100" value="0">
  <span id="clock" class="chip"></span>
</div>
<div class="bar small">
  <label><input type="radio" name="mode" value="replace" checked> a new banner replaces the one shown</label>
  <label><input type="radio" name="mode" value="queue"> banners queue, 6 s each</label>
  <label><input id="test" type="checkbox" checked> test mode (a development build of Pit Box)</label>
  <label><input id="only" type="checkbox"> the player's messages only, below</label>
</div>
<div class="bar small" id="state"></div>
<div class="screen" id="screen"><div class="stage" id="stage">
  <div class="banner" id="banner" hidden><b>Pit Box</b><span></span><i></i></div>
  <div class="appbar"><div class="list" id="applist"></div><div class="hot"></div><div class="strip"></div></div>
</div></div>
<table id="rows"></table>
</main>
<script>
const DATA = __DATA__;
const SHOWN_MS = 6000;
const $ = (id) => document.getElementById(id);
const clock = (ms) => { const s = Math.floor(ms / 1000); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`; };
const text = (el, s) => { el.textContent = s; return el; };
let race = null, T = 0, playing = false, lastFrame = 0, messages = [], banners = [], phases = [];

for (const [k, r] of DATA.entries()) {
  const o = document.createElement("option");
  o.value = k;
  o.textContent = `${r.id} — ${r.rulesets.length} ruleset(s): ${r.rulesets.slice(0, 3).join(", ")}${r.rulesets.length > 3 ? "…" : ""}`;
  $("profile").append(o);
}

function load(k) {
  race = DATA[k];
  const about = $("about");
  about.replaceChildren();
  if (race.failure) { text(about, "The app failed: " + race.failure); return; }
  const ul = document.createElement("ul");
  for (const r of race.rules) ul.append(text(document.createElement("li"), r));
  if (!race.rules.length) ul.append(text(document.createElement("li"), "Nothing for the app."));
  about.append(text(document.createElement("div"), race.rulesets.join(" · ")), ul);
  messages = race.rows.filter((r) => r.kind === "message");
  banners = messages.filter((r) => r.banner);
  phases = [];
  let open = null;
  for (const e of race.journal) {
    if (e.kind === "formation" || e.kind === "safety_car") {
      open = { from: e.t, to: Infinity, label: e.kind === "formation" ? "Formation lap" : e.reason === "stage" ? "Caution: stage" : "Safety car" };
      phases.push(open);
    } else if (e.kind === "green" && open) { open.to = e.t; open = null; }
  }
  const table = $("rows");
  table.replaceChildren();
  for (const r of race.rows) {
    const tr = document.createElement("tr");
    tr.className = r.kind;
    tr.onclick = () => seek(r.t);
    const x = text(document.createElement("td"), r.text);
    x.className = "x";
    if (r.overlap) x.append(text(document.createElement("span"), `${r.overlap.toFixed(1)} s after the last`));
    if (r.overlap) x.lastChild.className = "over";
    for (const s of [clock(r.t), `lap ${r.lap}`, r.kind === "message" ? "" : r.who]) {
      const td = text(document.createElement("td"), s);
      td.className = "t";
      tr.append(td);
    }
    tr.append(x);
    table.append(tr);
  }
  $("seek").max = race.duration;
  ui.dismissed = {};
  buildBar();
  seek(0);
}

// The banner on screen at T: the last one within its 6 s, or, queued, each
// shown 6 s from the end of the one before.
function banner() {
  if (document.querySelector("input[name=mode]:checked").value === "replace") {
    let shown = null;
    for (const m of banners) if (m.t <= T && T - m.t < SHOWN_MS) shown = { m, delay: 0 };
    return shown;
  }
  let end = -Infinity;
  for (const m of banners) {
    const start = Math.max(m.t, end);
    end = start + SHOWN_MS;
    if (start > T) break;
    if (T < end) return { m, delay: start - m.t };
  }
  return null;
}

// The app's windows at T: what their function drew last, recorded from the
// script itself. The red strip at the right edge is the game's app bar and
// lists them all: the three of the manifest, which the player opens from it,
// and Pit Box's own, which the app opens while their phase lasts (a click
// closes one until its next opening). A window moves by its title bar — Pit
// Box's own, which has none (NO_TITLE_BAR), by any point — and the manifest's
// fold and close by their buttons. Where they start: where the app opens its
// own, and, for the others, clear of them.
const FONTS = { Consolas: "Consolas,ui-monospace,monospace", "Segoe UI": "'Segoe UI',system-ui,sans-serif" };
const HOME = { "Pit Box Referee": [1540, 770], "Pit Box Referee - test": [370, 430], "Pit Box - Settings": [1150, 340] };
const ui = { opened: new Set(["Pit Box Referee", "Pit Box Referee - test"]), folded: new Set(), dismissed: {}, pos: {}, z: {}, top: 10 };
let drag = null, barItems = [];
const shotMode = () => ($("test").checked ? "test" : "release");
const scale = () => $("screen").clientWidth / 1920;

// What a window drew last at T, and when the opening it belongs to began.
function shotAt(win) {
  let last = null, run = 0, was = false;
  for (const s of win[shotMode()]) {
    if (s.t > T) break;
    if (s.open && !was) run = s.t;
    was = !!s.open;
    last = s;
  }
  return { last, run };
}
function shown(win) {
  const { last, run } = shotAt(win);
  return win.own ? !!(last && last.open) && ui.dismissed[win.name] !== run : ui.opened.has(win.name);
}
// The app bar's click: Pit Box's own window the app has open closes, and
// reopens; the others open and close.
function toggle(win) {
  if (win.own) {
    const { last, run } = shotAt(win);
    if (!(last && last.open)) return;
    if (ui.dismissed[win.name] === run) delete ui.dismissed[win.name];
    else ui.dismissed[win.name] = run;
  } else if (ui.opened.has(win.name)) ui.opened.delete(win.name);
  else { ui.opened.add(win.name); ui.z[win.name] = ++ui.top; }
  render();
}
// Dragged from (x, y): the pointer's offset in the 1920×1080 screen. The
// window is redrawn every frame, so the move is kept in the document's
// listeners, not in the element's.
function grab(e, name, x, y) {
  if (e.button !== 0) return;
  e.preventDefault();
  ui.z[name] = ++ui.top;
  drag = { name, dx: e.clientX / scale() - x, dy: e.clientY / scale() - y };
}
addEventListener("pointermove", (e) => {
  if (!drag) return;
  const clamp = (v, max) => Math.max(0, Math.min(max, Math.round(v)));
  ui.pos[drag.name] = [clamp(e.clientX / scale() - drag.dx, 1880), clamp(e.clientY / scale() - drag.dy, 1058)];
  render();
});
addEventListener("pointerup", () => (drag = null));

function buildBar() {
  const list = $("applist");
  list.replaceChildren();
  barItems = race.windows.map((win) => {
    const el = text(document.createElement("div"), win.name);
    el.className = "app";
    if (win.own) el.title = "The app opens it while its phase lasts";
    el.onclick = () => toggle(win);
    list.append(el);
    return { win, el };
  });
  const reset = text(document.createElement("div"), "Default layout");
  reset.className = "app reset";
  reset.onclick = () => { ui.pos = {}; ui.folded.clear(); ui.dismissed = {}; ui.z = {}; render(); };
  list.append(reset);
}

function drawOwn(win, shot) {
  const [x, y] = ui.pos[win.name] || [shot.x, shot.y];
  const div = document.createElement("div");
  div.className = "pbwin";
  Object.assign(div.style, { left: `${x}px`, top: `${y}px`, width: `${shot.w}px`, height: `${shot.h}px`, zIndex: ui.z[win.name] || 1 });
  div.onpointerdown = (e) => grab(e, win.name, x, y);
  for (const it of shot.items) {
    const el = document.createElement("div");
    if (it[0] === "rect") {
      Object.assign(el.style, { left: `${it[1]}px`, top: `${it[2]}px`, width: `${it[3] - it[1]}px`, height: `${it[4] - it[2]}px`, background: it[5] });
    } else if (it[0] === "dtext") {
      text(el, it[1]);
      Object.assign(el.style, { left: `${it[3]}px`, top: `${it[4]}px`, fontSize: `${it[2]}px`, color: it[5],
        fontFamily: FONTS[it[6]] || it[6], fontWeight: it[7] ? "700" : "400" });
    } else {
      text(el, `${it[1]}: not drawn here yet`);
      el.style.color = "#e8c33b";
    }
    div.append(el);
  }
  $("stage").append(div);
}
function drawWindows() {
  for (const old of document.querySelectorAll(".cspwin,.pbwin")) old.remove();
  for (const { win, el } of barItems) {
    el.classList.toggle("on", shown(win));
    el.classList.toggle("off", win.own && !(shotAt(win).last || {}).open);
  }
  for (const win of race.windows) {
    if (!shown(win)) continue;
    const { last } = shotAt(win);
    if (win.own) { drawOwn(win, last); continue; }
    const folded = ui.folded.has(win.name);
    const [x, y] = ui.pos[win.name] || HOME[win.name] || [40, 40];
    const div = document.createElement("div");
    div.className = "cspwin";
    Object.assign(div.style, { width: `${win.w}px`, height: folded ? "22px" : `${win.h}px`, left: `${x}px`, top: `${y}px`, zIndex: ui.z[win.name] || 1 });
    const head = text(document.createElement("div"), win.name);
    head.className = "head";
    head.onpointerdown = (e) => grab(e, win.name, x, y);
    const ctl = document.createElement("span");
    ctl.className = "ctl";
    for (const [glyph, act] of [
      [folded ? "⌃" : "⌄", () => (folded ? ui.folded.delete(win.name) : ui.folded.add(win.name))],
      ["✕", () => ui.opened.delete(win.name)],
    ]) {
      const b = text(document.createElement("span"), glyph);
      // On press, not on click: the window is redrawn every frame, and a click needs the same element at both ends.
      b.onpointerdown = (e) => { e.stopPropagation(); act(); render(); };
      ctl.append(b);
    }
    head.append(ctl);
    const body = document.createElement("div");
    body.className = "body";
    for (const [kind, s, ...rest] of last ? last.items : []) {
      const line = document.createElement("div");
      if (kind === "button") line.append(text(document.createElement("span"), s)), (line.firstChild.className = "btn");
      else if (kind === "other") text(line, `${s}: not drawn here yet`), (line.className = "other");
      else if (kind === "slider") text(line, `${s.replace(/##.*/, "")}  [ ${Math.round(rest[0])} % ]`);
      else if (kind === "checkbox") text(line, `${rest[0] ? "☑" : "☐"} ${s}`);
      else text(line, s);
      body.append(line);
    }
    div.append(head, body);
    $("stage").append(div);
  }
}

// The stage is a 1920×1080 screen: scaled to the page's width.
function fit() { $("stage").style.transform = `scale(${$("screen").clientWidth / 1920})`; }
addEventListener("resize", fit);

function render() {
  if (!race || race.failure) return;
  $("seek").value = T;
  text($("clock"), `${clock(T)} / ${clock(race.duration)}`);
  const b = banner();
  $("banner").hidden = !b;
  if (b) {
    text($("banner").querySelector("span"), b.m.text);
    text($("banner").querySelector("i"), b.delay > 0 ? `shown ${(b.delay / 1000).toFixed(1)} s late, behind the one before` : "");
  }
  let lap = 0;
  for (const l of race.laps) if (l.t <= T) lap = l.lap;
  const state = $("state");
  state.replaceChildren(text(document.createElement("span"), `Player's lap ${lap}`));
  state.firstChild.className = "chip";
  const phase = phases.find((p) => p.from <= T && T < p.to);
  if (phase) { state.append(text(document.createElement("span"), phase.label)); state.lastChild.className = "chip sc"; }
  drawWindows();
  const rows = $("rows").rows;
  let now = -1;
  for (let k = 0; k < race.rows.length; k++) if (race.rows[k].t <= T) now = k;
  for (let k = 0; k < rows.length; k++) rows[k].classList.toggle("now", k === now);
}

function seek(t) { T = Math.max(0, Math.min(race.duration, t)); render(); }
function frame(at) {
  if (!playing) return;
  T += (at - lastFrame) * Number($("speed").value);
  lastFrame = at;
  if (T >= race.duration) { T = race.duration; playing = false; text($("play"), "Play"); }
  render();
  requestAnimationFrame(frame);
}
$("play").onclick = () => {
  playing = !playing;
  text($("play"), playing ? "Pause" : "Play");
  if (playing) { lastFrame = performance.now(); requestAnimationFrame(frame); }
};
$("seek").oninput = (e) => seek(Number(e.target.value));
$("next").onclick = () => { const m = messages.find((m) => m.t > T + 50); if (m) seek(m.t); };
$("prev").onclick = () => { const m = messages.filter((m) => m.t < T - 50).pop(); if (m) seek(m.t); };
$("profile").onchange = (e) => load(Number(e.target.value));
$("only").onchange = (e) => document.body.classList.toggle("player", e.target.checked);
$("test").onchange = render;
for (const r of document.querySelectorAll("input[name=mode]")) r.onchange = render;
fit();
load(0);
</script></body></html>
]==]

local at = PAGE:find('__DATA__', 1, true)
local f = assert(io.open(OUT, 'w'))
f:write(PAGE:sub(1, at - 1), json(data), PAGE:sub(at + #'__DATA__'))
f:close()
print(('referee race: %d profiles, %d failed: %s'):format(#data, failed, OUT))
os.exit(failed == 0 and 0 or 1)
