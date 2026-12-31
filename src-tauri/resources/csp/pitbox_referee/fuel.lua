-- The fuel allocation (DISC§12.3): the fuel a car may take for the whole
-- race, its start fuel included, and refuels at most. Fuel beyond it is not
-- added — put back on the way out, as the team had none left —, the player
-- sees what is left, an AI asks for no more than that.
--
-- The referee's script (`pitbox_referee.lua`) calls it at the start and at
-- each stop, and gives it what it needs (`M.install`).

local M = {}

local sim = ac.getSim()
-- What the referee gives, under the names it has there (`M.install`).
local rules, canAct, note, tell, REFUEL_L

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

function M.say(car, a)
  local text = string.format('Fuel allocation: %.0f L left', math.max(0, a.left))
  if a.refuels then text = text .. string.format(', %d refuel(s)', a.refuels) end
  tell(car, text)
end

-- At the start: the start fuel counts, anything above the allocation off.
function M.start(i, car, s)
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
  M.say(car, a)
end

-- On the way out of the box: the fuel taken counted, what goes beyond the
-- allocation or the refuels put back. Returns the fuel the car leaves with.
function M.hold(i, car, s)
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
  M.say(car, a)
  return s.fuel + allowed
end

-- `r`: what the referee gives, once, as its script ends: the rules and the
-- journal, and the litres above which fuel was added.
function M.install(r)
  rules, canAct, note, tell, REFUEL_L = r.rules, r.canAct, r.note, r.tell, r.REFUEL_L
end

return M
