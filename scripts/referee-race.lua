-- A simulated race for the Pit Box app (src-tauri/resources/csp/pitbox_referee):
-- the app's script runs a whole race in the stand-in game of referee-game.lua,
-- once per profile of the built-in rulesets, and the timeline of what it did
-- is written as one HTML page — the messages the player sees, when, and
-- whether one comes before the last one left the screen; the journal; what
-- the app asked of the game.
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

local function fmt(ms)
  local s = math.floor(ms / 1000)
  return string.format('%d:%02d', math.floor(s / 60), s % 60)
end

local function esc(s)
  return (tostring(s):gsub('&', '&amp;'):gsub('<', '&lt;'):gsub('>', '&gt;'))
end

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
  local w = stand_in.game(SCRIPT, { sanctions = s }, {
    sessions = { { type = SessionType.Race, laps = laps } },
    cars = cars,
    trackLengthM = TRACK_M,
  })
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

  local seenCalls, seenMessages, seenEvents = 0, 0, 0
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
      elseif name ~= 'allowCarDRS' and name ~= 'setAISplineOffset' then
        add('call', i, name .. ' ' .. tostring(v))
      end
    end
    seenCalls = #w.calls
    for k = seenMessages + 1, #w.messages do
      local text = w.messages[k]
      local t = w.sim.currentSessionTime
      add('message', 0, text)
      -- Over a message still on the screen: the game shows one at a time.
      if t - lastMessage < MESSAGE_S * 1000 then timeline[#timeline].overlap = (t - lastMessage) / 1000 end
      lastMessage = t
      local sg = text:match('^Stop%-and%-go: stop (%d+) s')
      if sg then sgPending[#sgPending + 1] = tonumber(sg) end
    end
    seenMessages = #w.messages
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
    finished = true
    for i = 0, n - 1 do
      if not w.cars[i].isRaceFinished then finished = false end
    end
  end
  add('end', 0, finished and 'race over' or 'time out: the race did not finish')
  return timeline
end

-- The page: the profiles, each with its rules, rulesets and timeline.
local html = {}
local function out(s) html[#html + 1] = s end
out([[<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Pit Box referee — simulated races</title>
<style>
body{font:14px/1.45 system-ui,sans-serif;margin:0;background:#111;color:#ddd}
main{max-width:1100px;margin:auto;padding:24px}
h1{font-size:22px}h2{font-size:17px;margin-top:40px;border-top:1px solid #333;padding-top:16px}
.muted{color:#888}.rules li{margin:2px 0}
table{border-collapse:collapse;width:100%;margin-top:8px}
td{padding:3px 8px;border-bottom:1px solid #222;vertical-align:top}
td.t{font-variant-numeric:tabular-nums;color:#999;white-space:nowrap}
tr.call td.x{color:#7aa7d9}tr.event td.x{color:#aaa}tr.end td.x{color:#888;font-style:italic}
.banner{display:inline-block;background:rgba(20,20,20,.92);border-left:3px solid #e8c33b;padding:4px 10px;color:#fff}
.banner b{color:#e8c33b;margin-right:8px}
.overlap{color:#ff7b6b;margin-left:8px}
body.player tr.call,body.player tr.event{display:none}
nav a{margin-right:8px;color:#e8c33b}
</style></head><body><main>
<h1>Pit Box referee — simulated races</h1>
<p class="muted">The app's script run outside the game for every profile of the built-in rulesets: a toy race of 8 cars
(steady speeds, the AI obeying at once), the player off four times, touching a car, stopping once with the pit lane taken
too fast, an AI stopped on the track past half the race. It shows the app's decisions and their timing, not what the game
does with them. A message the game shows for 6 s; <span class="overlap">red</span>: it came over the previous one.</p>
<p><label><input type="checkbox" onchange="document.body.classList.toggle('player',this.checked)"> What the player sees only</label></p>
<nav>]])
local profiles = {}
for _, id in ipairs(IDS) do
  profiles[#profiles + 1] = dofile(DIR .. '/' .. id .. '.lua')
  out('<a href="#' .. id .. '">' .. id .. '</a>')
end
out('</nav>')
local failed = 0
for _, p in ipairs(profiles) do
  out('<h2 id="' .. p.id .. '">' .. p.id .. '</h2>')
  out('<p class="muted">' .. esc(table.concat(p.rulesets, ' · ')) .. '</p><ul class="rules">')
  for _, r in ipairs(p.rules) do out('<li>' .. esc(r) .. '</li>') end
  out('</ul>')
  local ok, timeline = pcall(run, p)
  if not ok then
    failed = failed + 1
    print(('referee race %s: %s'):format(p.id, timeline))
    out('<p class="overlap">The app failed: ' .. esc(timeline) .. '</p>')
  else
    out('<table>')
    for _, e in ipairs(timeline) do
      local names = {}
      for k, car in ipairs(e.cars) do names[k] = car == 0 and 'player' or tostring(car) end
      local who = e.cars[1] == 0 and #e.cars == 1 and 'player' or ('AI ' .. table.concat(names, ', '))
      local text = e.kind == 'message'
        and ('<span class="banner"><b>Pit Box</b>' .. esc(e.text) .. '</span>'
          .. (e.overlap and string.format('<span class="overlap">%.1f s after the last</span>', e.overlap) or ''))
        or esc(e.text)
      out(string.format('<tr class="%s"><td class="t">%s</td><td class="t">lap %d</td><td class="t">%s</td><td class="x">%s</td></tr>',
        e.kind, fmt(e.t), e.lap, e.kind == 'message' and '' or who, text))
    end
    out('</table>')
  end
end
out('</main></body></html>')
local f = assert(io.open(OUT, 'w'))
f:write(table.concat(html, '\n'))
f:close()
print(('referee race: %d profiles, %d failed: %s'):format(#profiles, failed, OUT))
os.exit(failed == 0 and 0 or 1)
