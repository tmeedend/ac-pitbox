-- The tyre sets of a car, as CSP names them: which are dry, which to fit next.

local M = {}

-- More tyre sets than any car has: what CSP answers past the last one is not
-- documented.
local MOST = 16

-- The tyre sets of car `i`: `{ index, short, long }`, up to the first one CSP
-- does not name, or names again.
function M.of(i)
  local list, seen = {}, {}
  for k = 0, MOST - 1 do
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
function M.nextDry(i)
  local fitted = ac.getCar(i).compoundIndex
  local first, after
  for _, tyre in ipairs(M.of(i)) do
    if tyre.index ~= fitted and isDry(tyre) then
      first = first or tyre.index
      if tyre.index > fitted then after = after or tyre.index end
    end
  end
  return after or first
end

return M
