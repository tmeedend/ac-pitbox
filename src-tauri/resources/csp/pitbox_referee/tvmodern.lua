-- Today's television (DISC§6.5; docs/essais-championnats/ux, the mockup
-- TVModern, at its 1920 × 1080), over the picture while the player watches:
-- the timing tower, race control's band, the battle under a second, the
-- fastest lap; the tower's header yellow while the race is neutralised.
-- Pieces of our own: no logo, font or colour of a real broadcast or team.
-- `tv.lua` decides when; this module draws.

local P = require('paint')
local lex = require('lexicon')
local timing = require('timing')
local rect, text, width, textRight = P.rect, P.text, P.width, P.textRight

local M = {}

local function hex(h)
  return rgbm(tonumber(h:sub(1, 2), 16) / 255, tonumber(h:sub(3, 4), 16) / 255, tonumber(h:sub(5, 6), 16) / 255, 1)
end

-- The tyre's ring by the first letter of its short name; grey for another.
local TYRES = { S = hex('e1251b'), M = hex('f2c230'), H = hex('ededed'), I = hex('2fd47a'), W = hex('4ca8ff') }
local OTHER_TYRE = hex('a9aab3')
-- The colours of the cars whose championship team has none: one per team as the
-- game names it, else per car model, as they come.
local PALETTE = { hex('2d7ff9'), hex('19b38a'), hex('e85d1f'), hex('8a5cf6'), hex('c9cdd6'), hex('d9468f'), hex('8fbf2f'),
  hex('14a3c7'), hex('b98a3c'), hex('5f6fd0') }
local given, count, colors = {}, 0, {}

local app = nil
function M.install(a)
  app, given, count, colors = a, {}, 0, {}
end

local function teamColor(i)
  if colors[i] then return colors[i] end
  local c = app.job.context.cars[i + 1]
  local own = c and c.color and c.color:match('^#(%x%x%x%x%x%x)$')
  if own then
    colors[i] = hex(own)
  else
    local team = ac.getDriverTeam and ac.getDriverTeam(i)
    local key = team and team ~= '' and team or ac.getCarID and ac.getCarID(i) or ''
    if not given[key] then
      given[key] = PALETTE[count % #PALETTE + 1]
      count = count + 1
    end
    colors[i] = given[key]
  end
  return colors[i]
end

-- Three letters of the surname, accents kept whole (« AI 3 »: AI3).
local function code(name)
  local out = {}
  for ch in name:gmatch('[%w\194-\244][\128-\191]*') do
    if #out < 3 then out[#out + 1] = ch end
  end
  return table.concat(out)
end

-- What the tower says of a car: its gap to the one ahead, or where it is.
local function valueOf(car)
  if app.retired(car.index) then return 'OUT' end
  if car.isInPitlane then return 'IN PIT' end
  if car.racePosition == 1 then return 'LEADER' end
  local said = timing.said(car)
  return said and '+' .. said or ''
end

local ROWS, ROW_H = 11, 38
local X, Y, TOWER_W, HEAD_H = 40, 56, 330, 44

-- The tower: the first cars, the player's line in the last place when further
-- back, and how many more run.
local function tower(t, C, name)
  local cars = {}
  for i = 0, app.sim.carsCount - 1 do
    local car = ac.getCar(i)
    if car then cars[#cars + 1] = car end
  end
  table.sort(cars, function(a, b) return a.racePosition < b.racePosition end)
  local shown, mine = {}, nil
  for k, car in ipairs(cars) do
    if k <= ROWS then shown[k] = car end
    if car.index == 0 then mine = k end
  end
  if mine and mine > ROWS then shown[ROWS] = cars[mine] end
  local more = #cars - #shown
  rect(X, Y, X + TOWER_W, Y + HEAD_H + #shown * ROW_H + (more > 0 and ROW_H or 0), C.order)
  local kind = app.neutralised()
  local leader = cars[1]
  local lap, laps = 1, nil
  if leader then lap, laps = app.racing(leader) end
  local said = 'LAP ' .. lap .. (laps and '/' .. laps or '')
  if kind == 'safety_car' or kind == 'virtual' then
    rect(X, Y, X + TOWER_W, Y + HEAD_H, C.flag)
    -- « VIRTUAL SAFETY CAR » takes the lap's room at the size of the other.
    text(lex.say(kind == 'virtual' and 'Virtual safety car' or 'Safety car'):upper(), 22, X + 14, Y + 9, C.onFlag, t.fonts.name)
    textRight(said, 22, X + TOWER_W - 14, Y + 9, C.onFlag, t.fonts.name)
  else
    text(said, 24, X + 14, Y + 8, C.name, t.fonts.name)
    textRight('INTERVAL', 18, X + TOWER_W - 14, Y + 12, C.soft, t.fonts.soft)
    rect(X, Y + HEAD_H - 2, X + TOWER_W, Y + HEAD_H, C.rule)
  end
  local y = Y + HEAD_H
  for _, car in ipairs(shown) do
    local i, me = car.index, car.index == 0
    local ink = me and C.onTile or C.name
    if me then rect(X, y, X + TOWER_W, y + ROW_H, C.tile) end
    textRight(tostring(car.racePosition), 22, X + 42, y + 6, ink, t.fonts.name)
    rect(X + 52, y + 7, X + 58, y + 31, teamColor(i))
    text(me and 'YOU' or code(name(i)), 24, X + 70, y + 5, ink, t.fonts.name)
    local value = valueOf(car)
    textRight(value, 21, X + TOWER_W - 46, y + 7, me and C.onTile or C.soft, t.fonts.soft)
    local tyre = ac.getTyresName and ac.getTyresName(i)
    local letter = tyre and tyre:match('%a')
    if letter then
      letter = letter:upper()
      local ring = TYRES[letter] or OTHER_TYRE
      -- On a disc of the tower's: the ring is read on the player's white line too.
      rect(X + TOWER_W - 36, y + 8, X + TOWER_W - 14, y + 30, C.disc, 11)
      P.outline(X + TOWER_W - 36, y + 8, X + TOWER_W - 14, y + 30, ring, 11, 2.5)
      text(letter, 14, X + TOWER_W - 25 - width(letter, 14, t.fonts.name) / 2, y + 10.5, C.name, t.fonts.name)
    end
    y = y + ROW_H
  end
  if more > 0 then text('+ ' .. more .. ' MORE', 18, X + 14, y + 8, C.number, t.fonts.soft) end
end

-- Race control's word, at the top: `said`, the player's own when `you`.
local BAND_MAX = 860
function M.band(t, C, W, said, you)
  local tag = 'RACE CONTROL'
  local line = P.wrap((you and 'YOU · ' or '') .. said, 28, BAND_MAX, t.fonts.name, 1)[1]
  local tw, lw = 32 + width(tag, 22, t.fonts.name), 40 + width(line, 28, t.fonts.name)
  -- Right of the tower on a narrow screen.
  local x = math.max((W - tw - lw) / 2, X + TOWER_W + 20)
  rect(x, Y, x + tw, Y + 50, C.flag)
  text(tag, 22, x + 16, Y + 12, C.onFlag, t.fonts.name)
  rect(x + tw, Y, x + tw + lw, Y + 50, C.band)
  text(line, 28, x + tw + 20, Y + 8, C.name, t.fonts.name)
end

-- The battle of the car followed: the car a place ahead or behind within a
-- second, shown until it is a little more, so that it does not flicker.
local BATTLE_MS, BATTLE_OVER_MS = 1000, 1200
local battling = false
local function battleOf(car)
  local most = battling and BATTLE_OVER_MS or BATTLE_MS
  local behind = timing.neighbour(car, 1)
  local a, b = timing.interval(car), behind and timing.interval(behind)
  battling = true
  if a and a < most and (not b or a <= b) then return timing.neighbour(car, -1), car, a end
  if b and b < most then return car, behind, b end
  battling = false
end

local CARD_Y, CARD_H = 900, 92
local function battle(t, C, name, focused)
  local car = ac.getCar(focused)
  if not car or car.isInPitlane or car.lapCount < 1 or car.isRaceFinished then return end
  local front, back, ms = battleOf(car)
  if not front or not back or front.isInPitlane or back.isInPitlane then return end
  local function side(c, x, right)
    local place, who = 'P' .. c.racePosition, name(c.index)
    local w = math.max(width(who, 34, t.fonts.name), 110) + 44
    rect(x, CARD_Y, x + w, CARD_Y + CARD_H, C.band)
    local bar = right and x + w - 8 or x
    rect(bar, CARD_Y, bar + 8, CARD_Y + CARD_H, teamColor(c.index))
    text(place, 20, x + 22, CARD_Y + 12, C.number, t.fonts.soft)
    text(who, 34, x + 22, CARD_Y + 38, C.name, t.fonts.name)
    return x + w
  end
  local x = side(front, X, false)
  rect(x, CARD_Y, x + 210, CARD_Y + CARD_H, C.tile)
  local gap = string.format('%.3f', ms / 1000)
  text('GAP', 16, x + 105 - width('GAP', 16, t.fonts.soft) / 2, CARD_Y + 6, C.number, t.fonts.soft)
  text(gap, 38, x + 105 - width(gap, 38, t.fonts.name) / 2, CARD_Y + 20, C.onTile, t.fonts.name)
  local trend = timing.trend(back)
  if trend and trend <= -50 then
    local closing = string.format('CLOSING %.1f s / LAP', -trend / 1000)
    text(closing, 18, x + 105 - width(closing, 18, t.fonts.name) / 2, CARD_Y + 65, C.closing, t.fonts.name)
  end
  side(back, x + 210, true)
end

local function fastest(t, C, W, name, lapTime, p)
  local tag, who = 'FASTEST LAP', name(p.i)
  local line = lapTime(p.lap) .. ' · LAP ' .. p.n
  local tw = 40 + width(tag, 24, t.fonts.name)
  local lw = 48 + math.max(width(who, 34, t.fonts.name), width(line, 24, t.fonts.name))
  local x = W - 40 - tw - lw
  rect(x, CARD_Y, x + tw, CARD_Y + CARD_H, C.fastest)
  text(tag, 24, x + 20, CARD_Y + 31, C.name, t.fonts.name)
  rect(x + tw, CARD_Y, x + tw + lw, CARD_Y + CARD_H, C.band)
  text(who, 34, x + tw + 24, CARD_Y + 10, C.name, t.fonts.name)
  text(line, 24, x + tw + 24, CARD_Y + 53, C.fastestText, t.fonts.name)
end

-- The final result (`tv.result`) as the tower's big sister: the places, the
-- teams' colours, the names and the gaps, the player's line white; under it
-- what Pit Box adds and the points.
local SHEET_W, SHEET_Y, LINE_H = 900, 150, 54
function M.result(t, W, r, s)
  local C, bold, soft = t.colors, t.fonts.name, t.fonts.soft
  local x0, x1 = (W - SHEET_W) / 2, (W + SHEET_W) / 2
  local head, foot = 76, 60
  rect(x0, SHEET_Y, x1, SHEET_Y + head + #r.rows * LINE_H + foot, C.band)
  text('FINAL RESULT', 40, x0 + 24, SHEET_Y + 14, C.name, bold)
  local where = (ac.getTrackName and ac.getTrackName() or ''):upper()
  local laps = r.laps .. (r.laps == 1 and ' LAP' or ' LAPS')
  local room = SHEET_W - 48 - width('FINAL RESULT', 40, bold) - 40
  textRight(P.wrap(laps .. (where ~= '' and ' · ' .. where or ''), 22, room, soft, 1)[1], 22, x1 - 24, SHEET_Y + 28,
    C.soft, soft)
  rect(x0, SHEET_Y + head - 3, x1, SHEET_Y + head, C.rule)
  local y = SHEET_Y + head
  for _, row in ipairs(r.rows) do
    local me = row.i == 0
    local ink = me and C.onTile or C.name
    if me then rect(x0, y, x1, y + LINE_H, C.tile) end
    textRight(tostring(row.place), 30, x0 + 68, y + 9, ink, bold)
    rect(x0 + 84, y + 10, x0 + 92, y + LINE_H - 10, teamColor(row.i))
    text(s.name(row.i), 30, x0 + 110, y + 9, ink, bold)
    textRight(s.figure(row), 28, x1 - 24, y + 10, me and C.onTile or C.soft, bold)
    y = y + LINE_H
  end
  rect(x0, y, x1, y + 1, C.ruleSoft)
  text(r.verdict, 24, x0 + 24, y + 16, C.soft, soft)
  textRight(string.format('+%g PTS', r.points), 28, x1 - 24, y + 13, C.name, bold)
end

-- The race on screen: `t` the broadcast of the look, `s` what `tv.lua` knows —
-- `name(i)`, `lapTime(ms)`, the car `focused`, the `fastest` lap to show.
function M.draw(t, W, s)
  tower(t, t.colors, s.name)
  if not app.neutralised() then battle(t, t.colors, s.name, s.focused) end
  if s.fastest then fastest(t, t.colors, W, s.name, s.lapTime, s.fastest) end
end

return M
