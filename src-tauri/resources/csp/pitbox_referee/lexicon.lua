-- The words and units of the series (docs/SPEC-disciplines.md DISC§6.5):
-- stock car and American open-wheel say pace car and read their speeds in
-- mph; stock car alone says pass-through and pit road, IndyCar keeps
-- drive-through and pit lane. The app writes its messages in the common
-- words; what the player reads goes through `say`, once, where it is shown.
-- The units are the player's, from the game's own setting (Options > General,
-- MPH or KM/H), read through `setUnits`: the series' unit follows in
-- brackets where it differs.

local M = {}

local american, stock = false, false
local KMH_TO_MPH = 0.621371
local M_TO_FT = 3.28084
-- Whether the player reads imperial units; km/h until a reader says otherwise.
local reader = function() return false end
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

-- '1 lap', '3 laps'.
function M.laps(n)
  return n .. (n == 1 and ' lap' or ' laps')
end

-- `fn`: true when the player reads imperial units. An error or anything but
-- `true` reads as metric.
function M.setUnits(fn)
  reader = fn
end

local function imperial()
  local ok, v = pcall(reader)
  return ok and v == true
end

-- The player's speed unit, and a speed in km/h in it, whole.
function M.unit()
  return imperial() and 'mph' or 'km/h'
end

function M.speed(kmh)
  return math.floor((imperial() and kmh * KMH_TO_MPH or kmh) + 0.5)
end

-- A speed in the player's unit, then the series' own in brackets where the
-- two differ: « 80 km/h », « (50 mph) » (empty where they agree).
function M.speedText(kmh)
  local text = string.format('%d %s', M.speed(kmh), M.unit())
  if american == imperial() then return text, '' end
  return text, string.format(' (%d %s)', math.floor((american and kmh * KMH_TO_MPH or kmh) + 0.5), american and 'mph' or 'km/h')
end

-- A speed the rules fix, as they write it, then in the player's unit when
-- they read miles: « 80 km/h (50 mph) ».
function M.fixedSpeedText(kmh)
  return imperial() and string.format('%d km/h (%d mph)', kmh, M.speed(kmh)) or kmh .. ' km/h'
end

-- A distance in metres, in the player's unit: metres, or feet.
function M.distance(m)
  return math.floor((imperial() and m * M_TO_FT or m) + 0.5)
end

function M.distanceUnit()
  return imperial() and 'ft' or 'm'
end

function M.distanceText(m)
  return M.distance(m) .. ' ' .. M.distanceUnit()
end

return M
