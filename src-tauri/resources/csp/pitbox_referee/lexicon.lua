-- The words and units of the series (docs/SPEC-disciplines.md DISC§6.5):
-- stock car and American open-wheel say pace car and read their speeds in
-- mph; stock car alone says pass-through and pit road, IndyCar keeps
-- drive-through and pit lane. The app writes its messages in the common
-- words; what the player reads goes through `say`, once, where it is shown.

local M = {}

local american, stock = false, false
local KMH_TO_MPH = 0.621371
-- The patterns do not overlap, but for « in the pit lane », said first.
local AMERICAN = {
  { 'Safety car', 'Pace car' },
  { 'safety car', 'pace car' },
}
local STOCK = {
  { 'Speeding in the pit lane', 'Speeding on pit road' },
  { 'Drive%-through', 'Pass-through' },
  { 'drive%-through', 'pass-through' },
  { 'DRIVE%-THROUGH', 'PASS-THROUGH' },
  { 'Pit lane', 'Pit road' },
  { 'pit lane', 'pit road' },
  { 'PIT LANE', 'PIT ROAD' },
  { 'Pits ', 'Pit road ' },
  { 'pits ', 'pit road ' },
}

-- `american`: caution and mph; `stock_car`: and pass-through and pit road.
function M.set(on, stock_car)
  american = on == true
  stock = american and stock_car == true
end

function M.american()
  return american
end

-- Stock car's own words: pit road, pass-through, the free pass, stages.
function M.stock_car()
  return stock
end

-- A text in the series' words.
function M.say(text)
  if not american or type(text) ~= 'string' then return text end
  for _, w in ipairs(AMERICAN) do text = text:gsub(w[1], w[2]) end
  if stock then
    for _, w in ipairs(STOCK) do text = text:gsub(w[1], w[2]) end
  end
  return text
end

function M.unit()
  return american and 'mph' or 'km/h'
end

-- A speed in km/h, in the series' unit, whole.
function M.speed(kmh)
  return math.floor((american and kmh * KMH_TO_MPH or kmh) + 0.5)
end

return M
