-- The race strip (DISC§6.5; docs/essais-championnats/ux, the mockup
-- RaceStrip, at 0.64 of its 1920 × 1080): one line for the whole race — the
-- place, the laps, the gaps and where they are going, the last lap and the
-- best —; while the race is neutralised, what to hold instead. At its end, a
-- penalty to serve or the stop the player asked for, in place of the last lap:
-- a longer strip would leave the screen at a large scale.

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
-- that suits the car shown. `from`: the car behind of the two, whose gap it is.
local function gapCell(x, w, word, other, from, sign, shrinkingIsGood)
  if not other then return cell(x, w, word, '-') end
  local trend, said = timing.trend(from), timing.said(from)
  local moves = trend and math.abs(trend) >= STEADY_MS
  local value = said and sign .. said or '-'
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

local CALL_SIZE = 18
-- The tile at the strip's end: the penalty to serve and the laps left, red on
-- the last before the black flag and while not scored, else BOX once the
-- player asked for a stop, until the pit lane. Nil with neither.
local function call(app, car)
  local due = app.due(car)
  local s = due and lex.say(due.kind:upper() .. ' · '
      .. (due.unscored and 'NOT SCORED' or lex.laps(due.left):upper()))
    or car.isRequestingPitStop and not car.isInPitlane and 'BOX'
  if not s then return nil end
  local last = due and (due.last or due.unscored)
  return { s = s, w = P.width(s, CALL_SIZE, FIG) + 2 * PAD, fill = last and C.bad or C.warn,
    ink = last and C.onBad or C.onWarn }
end

-- Draws it from `x`, `w` wide, its text in the middle, smaller when too long.
local function callTile(tile, x, w)
  local size = CALL_SIZE * math.min(1, (w - 2 * PAD) / (tile.w - 2 * PAD))
  P.rect(x, 0, x + w, H, tile.fill)
  P.text(tile.s, size, x + (w - P.width(tile.s, size, FIG)) / 2, (H - size * 1.2) / 2, tile.ink, FIG)
end

local WIDTHS = { place = 112, lap = 156, gap = 204, last = 206 }
local function racing(app, car)
  H = 56
  local x = T.frame.bevel + 4
  local w = x + WIDTHS.place + WIDTHS.lap + 2 * WIDTHS.gap + WIDTHS.last
  local tile = call(app, car)
  body(w)
  P.rect(w - WIDTHS.last, 0, w, H, C.header, T.frame.round)
  -- Another car than the player's is named: the camera follows it.
  x = cell(x, WIDTHS.place, car.index == 0 and 'POSITION' or tv.nameOf(car.index), 'P' .. car.racePosition, '/ ' .. app.sim.carsCount)
  local lap, laps = app.racing(car)
  local left = app.sim.sessionTimeLeft
  x = cell(x, WIDTHS.lap, 'LAP', laps and (lap .. ' / ' .. laps) or tostring(lap),
    laps and (laps - lap > 0 and (laps - lap) .. ' TO GO' or 'LAST LAP')
      or left and left > 0 and string.format('%d:%02d LEFT', math.floor(left / 60000), math.floor(left / 1000) % 60) or nil)
  local front, back = timing.neighbour(car, -1), timing.neighbour(car, 1)
  x = gapCell(x, WIDTHS.gap, 'AHEAD', front, car, '+', true)
  x = gapCell(x, WIDTHS.gap, 'BEHIND', back, back, '-', false)
  if tile then
    callTile(tile, x, WIDTHS.last)
    return w
  end
  local best = tv.lapTime(car.bestLapTimeMs)
  cell(x, WIDTHS.last, 'LAST LAP', car.previousLapTimeMs > 0 and tv.lapTime(car.previousLapTimeMs) or '-',
    best ~= '' and 'BEST ' .. best or nil)
  return w
end

-- What to hold under a neutralisation, in capitals.
local function hold(p)
  if not p or p.kind == 'pit' then return 'PIT LANE' end
  if p.ahead then return (lex.distanceText(15) .. ' behind '):upper() .. tv.nameOf(p.ahead) end
  return (p.fixed and lex.fixedSpeedText(p.target) or lex.speedText(p.target)):upper()
end

local function neutralised(app, car, kind)
  H = 42
  local p = app.pace()
  local size, small = T.size.boardSmall * 0.75, T.size.message
  local name = lex.say(kind == 'virtual' and app.virtualName() or 'Safety car'):upper()
  local lap, laps = app.racing(car)
  local state = p and (p.last and 'IN THIS LAP' or p.ending and 'ENDING')
    or 'LAP ' .. lap .. (laps and ' / ' .. laps or '')
  local x0 = T.frame.bevel + 4
  local head = P.run(name, size, 0, 0, nil, FIG, 0.04) + 2 * PAD
  local what = hold(p)
  local cells = { (car.index == 0 and '' or tv.nameOf(car.index) .. '  ') .. 'P' .. car.racePosition .. ' / ' .. app.sim.carsCount, state, 'HOLD  ' .. what }
  local w = x0 + head
  for _, s in ipairs(cells) do w = w + P.run(s, small, 0, 0, nil, FIG) + 2 * PAD end
  local tile = call(app, car)
  local all = w + (tile and tile.w or 0)
  body(all)
  P.rect(x0, 0, x0 + head, H, C.warn)
  P.run(name, size, x0 + PAD, (H - size * 1.2) / 2, C.onWarn, FIG, 0.04)
  local x = x0 + head
  for k, s in ipairs(cells) do
    if k > 1 then P.rect(x, 0, x + 1, H, C.line) end
    x = x + PAD + P.figure(s, small, x + PAD, (H - small * 1.2) / 2, k == 2 and p and p.last and C.warnText or C.txt) + PAD
  end
  if tile then callTile(tile, w, tile.w) end
  return all
end

-- Draws the strip in the look `t`; returns its height and its width.
function M.draw(app, t)
  T, C, COND, FIG = t, t.colors, t.fonts.cond, t.fonts.figure
  local car, kind = ac.getCar(app.subject()), app.neutralised()
  local w
  if kind == 'safety_car' or kind == 'virtual' then w = neutralised(app, car, kind) else w = racing(app, car) end
  return H, w
end

return M
