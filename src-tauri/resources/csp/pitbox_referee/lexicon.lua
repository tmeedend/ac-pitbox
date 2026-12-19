-- The words and units of the series (docs/SPEC-disciplines.md DISC§6.5):
-- stock car and American open-wheel say pass-through, pit road and pace car,
-- and read their speeds in mph. The app writes its messages in the common
-- words; what the player reads goes through `say`, once, where it is shown.

local M = {}

local american = false
local KMH_TO_MPH = 0.621371
-- Longest first is not needed: the patterns do not overlap.
local AMERICAN = {
  { 'Drive%-through', 'Pass-through' },
  { 'drive%-through', 'pass-through' },
  { 'DRIVE%-THROUGH', 'PASS-THROUGH' },
  { 'Pit lane', 'Pit road' },
  { 'pit lane', 'pit road' },
  { 'PIT LANE', 'PIT ROAD' },
  { 'Safety car', 'Pace car' },
  { 'safety car', 'pace car' },
  { 'Pits ', 'Pit road ' },
  { 'pits ', 'pit road ' },
}

function M.set(on)
  american = on == true
end

function M.american()
  return american
end

-- A text in the series' words.
function M.say(text)
  if not american or type(text) ~= 'string' then return text end
  for _, w in ipairs(AMERICAN) do text = text:gsub(w[1], w[2]) end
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
