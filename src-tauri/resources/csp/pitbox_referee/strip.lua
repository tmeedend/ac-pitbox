-- The race strip (DISC§6.5; docs/essais-championnats/ux, the mockup
-- RaceStrip, at 0.64 of its 1920 × 1080): one line for the whole race — the
-- place, the laps, the gaps and where they are going, the last lap and the
-- best —; while the race is neutralised, what to hold instead.

local P = require('paint')
local lex = require('lexicon')
local timing = require('timing')
local tv = require('tv')

local M = {}

local PAD = 12
-- A gap that moves by less than this a lap is steady, in milliseconds.
local STEADY_MS = 50

local T, C, COND, FIG, H

-- The strip's body and its red bevel.
local function body(w)
  P.rect(0, 0, w, H, C.bg, T.frame.round)
  local b = T.frame.bevel
  ui.drawQuadFilled(vec2(0, 0), vec2(b * P.K, 0), vec2(b * 0.55 * P.K, H * P.K), vec2(0, H * P.K), P.faded(C.mark))
end

-- A cell from `x`, `w` wide: its name, its figure, and an aside after it.
local function cell(x, w, name, value, aside, color)
  P.rect(x, 0, x + 1, H, C.line)
  P.text(P.wrap(name, T.size.label, w - 2 * PAD, COND, 1)[1], T.size.label, x + PAD, 8, C.muted, COND)
  local vw = P.figure(value, T.size.boardSmall, x + PAD, 19, C.txt)
  if aside then P.figure(aside, T.size.aside, x + PAD + vw + 8, 33, color or C.muted, COND) end
  return x + w
end

-- A gap's cell: an arrow down when it shrinks, up when it grows, green when
-- that suits the player.
local function gapCell(x, w, word, other, ms, trend, sign, shrinkingIsGood)
  if not other then return cell(x, w, word, '-') end
  local moves = trend and math.abs(trend) >= STEADY_MS
  local value = ms and string.format('%s%.3f', sign, ms / 1000) or '-'
  local good = moves and (trend < 0) == shrinkingIsGood
  local color = good and C.goodText or C.warnText
  -- The room of the arrow, drawn after.
  local after = cell(x, w, word .. ' · ' .. tv.nameOf(other.index), value,
    moves and string.format('   %.1f S/LAP', math.abs(trend) / 1000) or nil, color)
  if moves then
    local ax = x + PAD + P.run(value, T.size.boardSmall, 0, 0, nil, FIG) + 8
    local top, tip = 37, 44
    if trend > 0 then top, tip = tip, top end
    ui.drawQuadFilled(vec2(ax * P.K, top * P.K), vec2((ax + 7) * P.K, top * P.K), vec2((ax + 3.5) * P.K, tip * P.K),
      vec2((ax + 3.5) * P.K, tip * P.K), P.faded(color))
  end
  return after
end

local WIDTHS = { place = 112, lap = 156, gap = 204, last = 206 }
local function racing(app, car)
  H = 56
  local x = T.frame.bevel + 4
  local w = x + WIDTHS.place + WIDTHS.lap + 2 * WIDTHS.gap + WIDTHS.last
  body(w)
  P.rect(w - WIDTHS.last, 0, w, H, C.header, T.frame.round)
  x = cell(x, WIDTHS.place, 'POSITION', 'P' .. car.racePosition, '/ ' .. app.sim.carsCount)
  local lap, laps = app.racing(car)
  local left = app.sim.sessionTimeLeft
  x = cell(x, WIDTHS.lap, 'LAP', laps and (lap .. ' / ' .. laps) or tostring(lap),
    laps and (laps - lap > 0 and (laps - lap) .. ' TO GO' or 'LAST LAP')
      or left and left > 0 and string.format('%d:%02d LEFT', math.floor(left / 60000), math.floor(left / 1000) % 60) or nil)
  local front, back = timing.neighbour(car, -1), timing.neighbour(car, 1)
  x = gapCell(x, WIDTHS.gap, 'AHEAD', front, timing.interval(car), timing.trend(car), '+', true)
  x = gapCell(x, WIDTHS.gap, 'BEHIND', back, back and timing.interval(back), back and timing.trend(back), '-', false)
  local best = tv.lapTime(car.bestLapTimeMs)
  cell(x, WIDTHS.last, 'LAST LAP', car.previousLapTimeMs > 0 and tv.lapTime(car.previousLapTimeMs) or '-',
    best ~= '' and 'BEST ' .. best or nil)
  return w
end

-- What to hold under a neutralisation, in capitals.
local function hold(p)
  if not p or p.kind == 'pit' then return 'PIT LANE' end
  if p.ahead then return (lex.distanceText(15) .. ' behind '):upper() .. tv.nameOf(p.ahead) end
  return (lex.speedText(p.target)):upper()
end

local function neutralised(app, car, kind)
  H = 42
  local p = app.pace()
  local size, small = T.size.boardSmall * 0.75, T.size.message
  local name = lex.say(kind == 'virtual' and 'Virtual safety car' or 'Safety car'):upper()
  local lap, laps = app.racing(car)
  local state = p and (p.last and 'IN THIS LAP' or p.ending and 'ENDING')
    or 'LAP ' .. lap .. (laps and ' / ' .. laps or '')
  local x0 = T.frame.bevel + 4
  local tile = P.run(name, size, 0, 0, nil, FIG, 0.04) + 2 * PAD
  local what = hold(p)
  local cells = { 'P' .. car.racePosition .. ' / ' .. app.sim.carsCount, state, 'HOLD  ' .. what }
  local w = x0 + tile
  for _, s in ipairs(cells) do w = w + P.run(s, small, 0, 0, nil, FIG) + 2 * PAD end
  body(w)
  P.rect(x0, 0, x0 + tile, H, C.warn)
  P.run(name, size, x0 + PAD, (H - size * 1.2) / 2, C.onWarn, FIG, 0.04)
  local x = x0 + tile
  for k, s in ipairs(cells) do
    if k > 1 then P.rect(x, 0, x + 1, H, C.line) end
    x = x + PAD + P.figure(s, small, x + PAD, (H - small * 1.2) / 2, k == 2 and p and p.last and C.warnText or C.txt) + PAD
  end
  return w
end

-- Draws the strip in the look `t`; returns its height and its width.
function M.draw(app, t)
  T, C, COND, FIG = t, t.colors, t.fonts.cond, t.fonts.figure
  local car, kind = ac.getCar(0), app.neutralised()
  local w
  if kind == 'safety_car' or kind == 'virtual' then w = neutralised(app, car, kind) else w = racing(app, car) end
  return H, w
end

return M
