-- The probes of the test mode's window (a development build of Pit Box): CSP
-- calls never seen working in the game, for a trial to play by hand
-- (docs/essais-championnats/README.md, csp-en-jeu.md). Each button makes the
-- calls it names, nothing else, on the car chosen at the top.
--
-- The player drives and cannot take notes: the trace does it, in CSP's log
-- (`ac.log`, lines starting with `pitbox_probe`), never in the journal, which
-- Pit Box reads back. A line per button, then a line per change of each AI a
-- button has aimed at.

local M = {}

local sim = ac.getSim()
local TAG = 'pitbox_probe '
-- Under this a car is stopped; fuel is noted by steps of this much.
local STOPPED_KMH = 2
local FUEL_STEP_L = 0.5
-- The window's width in characters: a longer line is whole in the log.
local SHOWN = 50
-- More tyre sets than any car has: what CSP answers past the last one is not
-- documented.
local MOST_TYRES = 16

-- The referee's own reading of the four tyres' kilometres (`install`).
local tyreKms

local target = 1
local lines = {}
-- What each AI aimed at was at the previous frame, by index.
local watched = {}
-- The armed buttons: the AIs waiting for their box, for the pit exit.
local tyresArmed, cancelArmed = {}, {}
-- How an AI is kept at its box, each way to be tried on its own. Asked once,
-- right after the return to the box, the wait held nobody (Monza, 2026-12-30):
-- the calls are made again each frame.
local HOLDS = {
  { label = 'Hold: wait', calls = { { 'setAITimeToStart', 600 } } },
  { label = 'Hold: wait + brake', calls = { { 'setAITimeToStart', 600 }, { 'setAIStopCounter', 2 } } },
  { label = 'Hold: no throttle', calls = { { 'setAITopSpeed', 0 }, { 'setAIThrottleLimit', 0 } } },
}
-- The way each AI is held; the AIs launched ahead, their velocity given again
-- for a few frames, as the move could undo it.
local held, launched = {}, {}
local AHEAD_M, AHEAD_KMH, LAUNCH_FRAMES = 500, 80, 10
-- The buttons that go on and off, by car.
local parked, wing, playerParked = {}, {}, false

local function trace(i, text)
  local car = ac.getCar(i)
  -- Between two sessions the game's clock reads -1.8e308.
  local t = sim.currentSessionTime
  local line = string.format('t=%.1f lap=%d car=%d %s', math.abs(t) < 1e12 and t / 1000 or 0, car and car.lapCount or 0,
    i, text)
  ac.log(TAG .. line)
  lines[#lines + 1] = line
  if #lines > 3 then table.remove(lines, 1) end
end

-- The tyre sets of a car: `{ index, short, long }`, up to the first one CSP
-- does not name, or names again.
local function tyresOf(i)
  local list, seen = {}, {}
  for k = 0, MOST_TYRES - 1 do
    local short, long = ac.getTyresName(i, k), ac.getTyresLongName(i, k)
    local key = (short or '') .. '|' .. (long or '')
    if key == '|' or seen[key] then break end
    seen[key] = true
    list[#list + 1] = { index = k, short = short or '', long = long or '' }
  end
  return list
end

local WET_SHORT = { w = true, wet = true, i = true, int = true, inter = true }
local function isDry(tyre)
  local long = tyre.long:lower()
  return not (WET_SHORT[tyre.short:lower()] or long:find('wet') or long:find('rain') or long:find('inter'))
end

-- The dry set after the one fitted, back to the first past the last; nil when
-- the car has no other.
local function nextDry(i)
  local fitted = ac.getCar(i).compoundIndex
  local first, after
  for _, tyre in ipairs(tyresOf(i)) do
    if tyre.index ~= fitted and isDry(tyre) then
      first = first or tyre.index
      if tyre.index > fitted then after = after or tyre.index end
    end
  end
  return after or first
end

local function stateOf(car)
  local atPits = car.isInPit or car.isInPitlane
  return {
    going = car.isAIGoingToPits,
    lane = car.isInPitlane,
    pit = car.isInPit,
    compound = car.compoundIndex,
    fuel = car.fuel,
    kms = tyreKms(car),
    gear = atPits and car.gear or nil,
    stopped = car.speedKmh < STOPPED_KMH,
  }
end

local function shown(v)
  if type(v) == 'number' and v % 1 ~= 0 then return string.format('%.2f', v) end
  return tostring(v)
end

-- Makes `calls`, each `{ function of physics, its arguments… }`, in order, and
-- traces them as made. An AI is watched from just before its first call.
local function press(label, i, ...)
  if i ~= 0 and not watched[i] then watched[i] = stateOf(ac.getCar(i)) end
  local made = {}
  for _, call in ipairs({ ... }) do
    local args = {}
    for k = 2, #call do args[#args + 1] = shown(call[k]) end
    local text = call[1] .. '(' .. table.concat(args, ', ') .. ')'
    local f = physics[call[1]]
    if not f then
      text = text .. ' not in this CSP'
    else
      local answer = f(unpack(call, 2))
      if answer ~= nil then text = text .. ' -> ' .. tostring(answer) end
    end
    made[#made + 1] = text
  end
  trace(i, '[' .. label .. '] ' .. table.concat(made, '; '))
end

-- The calls of a hold on car `i`; one left standing still would retire.
local function holdCalls(i, hold)
  local calls = { { 'preventAIFromRetiring', i } }
  for _, c in ipairs(hold.calls) do calls[#calls + 1] = { c[1], i, c[2] } end
  return calls
end

-- What changed on an AI since the previous frame, a line each.
local function watch(i, car, was)
  local now = stateOf(car)
  local function changed(name, before, after)
    if before ~= after then trace(i, name .. ': ' .. shown(before) .. ' -> ' .. shown(after)) end
  end
  changed('isAIGoingToPits', was.going, now.going)
  changed('isInPitlane', was.lane, now.lane)
  changed('isInPit', was.pit, now.pit)
  if was.compound ~= now.compound then
    trace(i, string.format('compoundIndex: %d -> %d (%s)', was.compound, now.compound,
      tostring(ac.getTyresLongName(i, now.compound))))
  end
  if math.abs(now.fuel - was.fuel) >= FUEL_STEP_L then
    changed('fuel', was.fuel, now.fuel)
  else
    -- Kept until the step is reached: a slow refuel is seen too.
    now.fuel = was.fuel
  end
  if was.kms and now.kms then
    local new = {}
    for k = 0, 3 do
      if now.kms[k] < was.kms[k] then new[#new + 1] = tostring(k) end
    end
    if #new > 0 then trace(i, 'tyreVirtualKM back to zero: wheels ' .. table.concat(new, ' ')) end
  end
  if was.gear and now.gear then changed('gear', was.gear, now.gear) end
  if was.stopped ~= now.stopped then trace(i, now.stopped and 'stopped' or 'moving') end
  watched[i] = now
end

function M.install(app) tyreKms = app.tyreKms end

-- A new session: nothing stays armed, and the cars put back on their slots
-- are no change to note.
function M.reset()
  tyresArmed, cancelArmed, held, launched = {}, {}, {}, {}
  for i in pairs(watched) do
    local car = ac.getCar(i)
    watched[i] = car and stateOf(car) or nil
  end
end

function M.update()
  for i, hold in pairs(held) do
    for _, call in ipairs(holdCalls(i, hold)) do
      if physics[call[1]] then physics[call[1]](unpack(call, 2)) end
    end
  end
  for i, l in pairs(launched) do
    physics.setCarVelocity(i, l.velocity)
    l.frames = l.frames - 1
    if l.frames <= 0 then launched[i] = nil end
  end
  for i = 1, sim.carsCount - 1 do
    local was, car = watched[i], ac.getCar(i)
    if was and car then
      local left = was.lane and not car.isInPitlane
      watch(i, car, was)
      if tyresArmed[i] and car.isInPit and car.speedKmh < STOPPED_KMH then
        tyresArmed[i] = nil
        press('Tyres in box', i, { 'setAITyres', i, nextDry(i) })
      end
      if cancelArmed[i] and left then
        cancelArmed[i] = nil
        press('Cancel on exit', i, { 'setAIPitStopRequest', i, false })
      end
    end
  end
end

-- The laps a car still has to run; nil in a session that counts none.
local function lapsLeft(car)
  local session = ac.getSession(sim.currentSessionIndex)
  local laps = session and session.laps or 0
  return laps > 0 and math.max(0, laps - car.lapCount) or nil
end

local function dumpCars()
  trace(0, string.format('[Dump cars] csp=%s (%s) track=%s physics.allowed=%s', tostring(ac.getPatchVersion()),
    tostring(ac.getPatchVersionCode()), tostring(ac.getTrackFullID()), tostring(physics.allowed())))
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.isConnected then
      local tyres, programs = {}, {}
      for _, t in ipairs(tyresOf(i)) do tyres[#tyres + 1] = t.index .. ':' .. t.short .. '/' .. t.long end
      for k = 0, (car.mgukDeliveryCount or 0) - 1 do
        programs[#programs + 1] = k .. ':' .. tostring(ac.getMGUKDeliveryName(i, k))
      end
      trace(i, string.format('model=%s tyres=[%s] fitted=%d fuel=%s maxFuel=%s fuelPerLap=%s lapsLeft=%s '
        .. 'drsPresent=%s drsAvailable=%s drsActive=%s mgukDelivery=%s mgukDeliveryCount=%s programs=[%s]',
        tostring(ac.getCarID(i)), table.concat(tyres, ', '), car.compoundIndex, shown(car.fuel), shown(car.maxFuel),
        shown(car.fuelPerLap), tostring(lapsLeft(car)), tostring(car.drsPresent), tostring(car.drsAvailable),
        tostring(car.drsActive), tostring(car.mgukDelivery), tostring(car.mgukDeliveryCount),
        table.concat(programs, ', ')))
    end
  end
end

local function fillForTheRace()
  local label = 'Fill for the race'
  for i = 0, sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car and car.isConnected then
      local left, perLap = lapsLeft(car), car.fuelPerLap or 0
      if not left then
        trace(i, '[' .. label .. '] not touched: this session counts no laps')
      elseif perLap <= 0 then
        trace(i, '[' .. label .. '] not touched: fuelPerLap still 0')
      else
        press(label, i, { 'setCarFuel', i, math.min(perLap * (left + 1), car.maxFuel) })
      end
    end
  end
end

-- The next AI in the game from the target, `step` 1 or -1; false without any.
local function aim(step)
  local n = sim.carsCount - 1
  for k = 1, n do
    local i = (target - 1 + k * step) % n + 1
    local car = ac.getCar(i)
    if car and car.isConnected then
      target = i
      return true
    end
  end
  return false
end

local function pits(i)
  if ui.button('Call') then press('Call', i, { 'setAIPitStopRequest', i, true }) end
  if ui.button('Cancel') then press('Cancel', i, { 'setAIPitStopRequest', i, false }) end
  local dry = nextDry(i)
  if dry and ui.button('Tyres now') then press('Tyres now', i, { 'setAITyres', i, dry }) end
  if dry and ui.button(tyresArmed[i] and 'Tyres in box: armed' or 'Tyres in box') then
    tyresArmed[i] = true
    press('Tyres in box: armed', i)
  end
  if ui.button(cancelArmed[i] and 'Cancel on exit: armed' or 'Cancel on exit') then
    cancelArmed[i] = true
    press('Cancel on exit: armed', i)
  end
end

local function fuel(i)
  local more = ac.getCar(i).fuel + 20
  if ui.button('+20 L, 1 lap') then press('+20 L, 1 lap', i, { 'overrideAIRequestedFuel', i, more, 1 }) end
  if ui.button('+20 L, default') then press('+20 L, default', i, { 'overrideAIRequestedFuel', i, more }) end
  if ui.button('Off') then press('Off', i, { 'overrideAIRequestedFuel', i, math.huge }) end
  if ui.button('Fill for the race') then fillForTheRace() end
end

-- Puts the AI on the road ahead of the player, already moving: does a car that
-- was not there join the race without a jolt?
local function putAhead(i)
  local at = (ac.getCar(0).splinePosition + AHEAD_M / sim.trackLengthM) % 1
  local here = ac.trackProgressToWorldCoordinate(at)
  local further = ac.trackProgressToWorldCoordinate((at + 5 / sim.trackLengthM) % 1)
  local velocity = (further - here):normalize() * (AHEAD_KMH / 3.6)
  held[i] = nil
  launched[i] = { velocity = velocity, frames = LAUNCH_FRAMES }
  press('Put ahead', i, { 'setAITimeToStart', i, 0 }, { 'setAIStopCounter', i, 0 }, { 'setAIThrottleLimit', i, 1 },
    { 'setAITopSpeed', i, AHEAD_KMH }, { 'setAICarPosition', i, here }, { 'awakeCar', i })
end

local function safetyCar(i)
  if held[i] then
    ui.text(held[i].label .. ' (on)')
  else
    for _, hold in ipairs(HOLDS) do
      if ui.button(hold.label) then
        held[i] = hold
        press(hold.label, i, { 'teleportCarTo', i, ac.SpawnSet.Pits }, unpack(holdCalls(i, hold)))
      end
    end
  end
  if ui.button('Release') then
    held[i] = nil
    press('Release', i, { 'setAITimeToStart', i, 0 }, { 'setAIStopCounter', i, 0 }, { 'setAITopSpeed', i, 1e9 },
      { 'setAIThrottleLimit', i, 1 }, { 'setAIPitStopRequest', i, false }, { 'setAILapsToComplete', i, 50 },
      { 'awakeCar', i })
  end
  if ui.button('Put ahead') then putAhead(i) end
  if ui.button('Gear 1') then press('Gear 1', i, { 'engageGear', i, 1 }) end
  if ui.button('80 km/h') then press('80 km/h', i, { 'setAITopSpeed', i, 80 }) end
  if ui.button('No limit') then press('No limit', i, { 'setAITopSpeed', i, 1e9 }) end
end

local function season2026(i)
  if ui.button(wing[i] and 'Wing: on' or 'Wing: off') then
    wing[i] = not wing[i]
    press('Wing', i, { 'setCarDRS', i, wing[i] })
  end
  local car = ac.getCar(i)
  local count = car.mgukDeliveryCount or 0
  if count > 1 and ui.button('Delivery +1') then
    press('Delivery +1', i, { 'setMGUKDelivery', i, (car.mgukDelivery + 1) % count })
  end
end

local function name(i)
  if ui.button('Rename') then press('Rename', i, { 'setAIDriverName', i, 'Test Driver' }) end
end

-- The calls that stop a car dead: the player's, and the AI aimed at.
local function noInput(i)
  if ui.button(playerParked and 'setCarNoInput: on' or 'setCarNoInput: off') then
    playerParked = not playerParked
    press('setCarNoInput', 0, { 'setCarNoInput', playerParked })
  end
  if ui.button('lockUserControlsFor(10)') then press('lock', 0, { 'lockUserControlsFor', 10 }) end
  if ui.button('lockUserControlsFor(0)') then press('unlock', 0, { 'lockUserControlsFor', 0 }) end
  if i and ui.button(string.format('setAINoInput(%d): %s', i, parked[i] and 'on' or 'off')) then
    parked[i] = not parked[i]
    press('setAINoInput', i, { 'setAINoInput', i, parked[i] })
  end
end

-- `canAct`: false where CSP refuses the physics; only the dump is left then,
-- which says so.
function M.draw(canAct)
  ui.text('Probes (csp-en-jeu.md):')
  if ui.button('Dump cars') then dumpCars() end
  if canAct then
    local at = ac.getCar(target)
    local any = sim.carsCount > 1 and (at and at.isConnected or aim(1))
    if any then
      ui.text('AI (you are car 0):')
      ui.sameLine()
      if ui.button('<') then aim(-1) end
      ui.sameLine()
      ui.text(tostring(target))
      ui.sameLine()
      if ui.button('>') then aim(1) end
      ui.sameLine()
      ui.text(ac.getDriverName(target) or '?')
      local i = target
      ui.treeNode('Pits', function() pits(i) end)
      ui.treeNode('Fuel', function() fuel(i) end)
      ui.treeNode('Safety car', function() safetyCar(i) end)
      ui.treeNode('2026', function() season2026(i) end)
      ui.treeNode('Name', function() name(i) end)
    end
    ui.treeNode('No input', function() noInput(any and target or nil) end)
  end
  for _, line in ipairs(lines) do ui.text(#line > SHOWN and line:sub(1, SHOWN) .. '...' or line) end
end

return M
