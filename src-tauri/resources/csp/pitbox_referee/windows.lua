-- The windows of the Pit Box app in the game (docs/SPEC-disciplines.md
-- DISC§6.5): one window per mechanism of the rules, drawn in Pit Box's own
-- look, opened by the app while its phase lasts, at a scale common to all
-- and one of its own. The referee's script (`pitbox_referee.lua`) decides;
-- this module shows what it decided and what the championship stands at.
--
-- Each window's draw function is a global named in `manifest.ini`; the
-- titles below are the manifest's names, which is how the app finds its
-- windows in the game (`ac.getAppWindows`).

local M = {}

-- What the player was told, with when (`{ t, text }`): the race control
-- window shows the last of it, and so does the test mode's window.
M.said = {}

-- The scales and the layout, kept by CSP between sessions.
local store = ac.storage({
  scale = 1,
  -- The app opens each window while its phase lasts, closes it after.
  auto = true,
  -- The default layout has been laid once: from then on, the player's own.
  laid = false,
  scale_race = 1,
  scale_qualifying = 1,
  scale_standings = 1,
  scale_pitboard = 1,
  scale_stop = 1,
})

local app = nil

-- Pit Box's own colours (src/lib/styles/global.css), the background a shade
-- see-through so the track shows behind.
local function hex(h, a)
  return rgbm(tonumber(h:sub(1, 2), 16) / 255, tonumber(h:sub(3, 4), 16) / 255, tonumber(h:sub(5, 6), 16) / 255, a or 1)
end
local C = {
  bg = hex('08080c', 0.86),
  panel = hex('0d0d12', 0.92),
  line = hex('1e1e26'),
  txt = hex('f2f2f4'),
  txt2 = hex('cfd2d9'),
  muted = hex('86868f'),
  faint = hex('4a4a55'),
  rosso = hex('d40000'),
  rossoBright = hex('ff5555'),
  green = hex('5dcaa5'),
  yellow = hex('f1d83c'),
  orange = hex('dd9440'),
  board = hex('000000', 0.94),
  -- Behind a chip, under a fresh line, a band of the stop window.
  shade = hex('000000', 0.5),
  fresh = hex('d40000', 0.18),
  mine = hex('d40000', 0.22),
  bandDone = hex('5dcaa5', 0.6),
  bandOpen = hex('f1d83c', 0.6),
}
local SANS = ui.DWriteFont('Segoe UI')
local BOLD = ui.DWriteFont('Segoe UI'):weight(ui.DWriteFont.Weight.Bold)
local MONO = ui.DWriteFont('Consolas')

-- The scale of the window being drawn: every size below is at scale 1.
local K = 1

local function rect(x1, y1, x2, y2, color)
  ui.drawRectFilled(vec2(x1 * K, y1 * K), vec2(x2 * K, y2 * K), color)
end

local function text(s, size, x, y, color, font)
  ui.pushDWriteFont(font or SANS)
  ui.dwriteDrawText(s, size * K, vec2(x * K, y * K), color or C.txt)
  ui.popDWriteFont()
end

local function width(s, size, font)
  ui.pushDWriteFont(font or SANS)
  local v = ui.measureDWriteText(s, size * K)
  ui.popDWriteFont()
  return v.x / K
end

-- `s` on lines that keep to `maxW`, `most` of them at most, the last one
-- cut short when the rest does not fit: a long message ran out of the
-- window, and on one line it lost its end (seen in the game).
local function wrap(s, size, maxW, font, most)
  local lines, line = {}, nil
  for word in s:gmatch('%S+') do
    local try = line and (line .. ' ' .. word) or word
    if line and width(try, size, font) > maxW then
      lines[#lines + 1], line = line, word
    else
      line = try
    end
  end
  lines[#lines + 1] = line or ''
  if #lines > most then
    local rest = table.concat(lines, ' ', most)
    for k = #lines, most + 1, -1 do lines[k] = nil end
    lines[most] = rest
  end
  local last = lines[#lines]
  if width(last, size, font) > maxW then
    repeat last = last:sub(1, -2) until #last <= 1 or width(last .. '...', size, font) <= maxW
    lines[#lines] = last .. '...'
  end
  return lines
end

-- Right-aligned at `x`.
local function textRight(s, size, x, y, color, font)
  text(s, size, x - width(s, size, font), y, color, font)
end

-- A label, Pit Box's small capitals.
local function label(s, x, y, color)
  text(s:upper(), 10, x, y, color or C.muted, BOLD)
end

-- A chip: a short word in a frame of its colour, from `x`. Returns where
-- the next one starts.
local function chipFrom(s, x, y, color)
  local w = width(s, 10, BOLD) + 12
  rect(x, y, x + w, y + 17, C.shade)
  rect(x, y, x + 2, y + 17, color)
  text(s, 10, x + 7, y + 2, color, BOLD)
  return x + w + 6
end

-- The same, right-aligned at `x`.
local function chip(s, x, y, color)
  chipFrom(s, x - width(s, 10, BOLD) - 12, y, color)
end

-- The panel every window stands on: dark, its left edge in Pit Box red.
local function panel(w, h)
  rect(0, 0, w, h, C.bg)
  rect(0, 0, 3, h, C.rosso)
end

local function seconds(ms)
  return string.format('%.1f', ms / 1000)
end

local function lapTime(ms)
  if not ms or ms <= 0 then return '-:--.---' end
  local s = ms / 1000
  return string.format('%d:%06.3f', math.floor(s / 60), s % 60)
end

local function clock(ms)
  local s = math.floor(ms / 1000)
  return string.format('%d:%02d', math.floor(s / 60), s % 60)
end

-- The windows, as the manifest names them; `at` their place in the default
-- layout on a 1920 × 1080 screen, brought to the player's.
local WINDOWS = {
  { id = 'race', title = 'Pit Box - Race control', w = 420, h = 150, at = { 750, 40 } },
  { id = 'qualifying', title = 'Pit Box - Qualifying', w = 300, h = 196, at = { 40, 240 } },
  { id = 'standings', title = 'Pit Box - Championship', w = 330, h = 262, at = { 1550, 200 } },
  { id = 'pitboard', title = 'Pit Box - Pit board', w = 220, h = 196, at = { 1660, 560 } },
  { id = 'stop', title = 'Pit Box - Pit stop', w = 330, h = 96, at = { 40, 900 } },
}
local byId = {}
for _, def in ipairs(WINDOWS) do byId[def.id] = def end

local function scaleOf(id)
  return store.scale * (store['scale_' .. id] or 1)
end

-- The game's handle on a window, found by its title; nil out of the game's
-- reach (no CSP window by that title yet), looked for again later.
local lookFor = 0
local function accessOf(def)
  if def.access then return def.access end
  if lookFor > 0 then return nil end
  for _, w in ipairs(ac.getAppWindows and ac.getAppWindows() or {}) do
    for _, d in ipairs(WINDOWS) do
      if w.title == d.title and not d.access then d.access = ac.accessAppWindow(w.name) end
    end
  end
  if not def.access then lookFor = 60 end
  return def.access
end

-- Whether each window's phase is on: what the session needs shown.
local function wanted(def)
  local kind = app.kind()
  local race = kind == 'race' or kind == 'sprint_race'
  -- The one lap says each time there as it is set (`onelap.lua`).
  if def.id == 'race' then return race or kind == 'one_lap_qualifying' end
  if def.id == 'qualifying' then return kind ~= nil and kind:find('qualifying') ~= nil end
  if def.id == 'standings' then return #app.job.context.cars > 0 and kind ~= 'practice' and kind ~= nil end
  if def.id == 'pitboard' then return race end
  if def.id == 'stop' then return race and app.rules.mandatory_stop ~= nil end
  return false
end

-- The default layout: each window at its place, at its scale, open when its
-- phase is on. Laid once every window is found: the game may list them only
-- after the first frames.
function M.layout()
  local sim = app.sim
  local sx, sy = (sim.windowWidth or 1920) / 1920, (sim.windowHeight or 1080) / 1080
  local found = 0
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      found = found + 1
      a:move(vec2(def.at[1] * sx, def.at[2] * sy))
      a:resize(vec2(def.w, def.h) * scaleOf(def.id))
      a:setVisible(wanted(def))
      def.open, def.scaled = wanted(def), scaleOf(def.id)
    end
  end
  store.laid = found == #WINDOWS
end

-- Each frame: the windows opened and closed with their phase — at its
-- change only, so that a window the player closed stays closed until the
-- next —, resized with their scale.
function M.update()
  lookFor = math.max(0, lookFor - 1)
  if not store.laid then
    M.layout()
    return
  end
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      local on = wanted(def)
      if store.auto and on ~= def.open then a:setVisible(on) end
      def.open = on
      local k = scaleOf(def.id)
      if k ~= def.scaled then
        a:resize(vec2(def.w, def.h) * k)
        def.scaled = k
      end
    end
  end
end

-- A message for the player: on the race control window when it is open,
-- else in the game's banner.
M.lapTime = lapTime

function M.tell(text)
  M.said[#M.said + 1] = { t = app and app.sim.currentSessionTime or 0, text = text }
  local race = byId.race.access
  if race and race:visible() then return end
  ac.setMessage('Pit Box', text, nil, 6)
end

-- How long a fresh message stands out, as the game's banner would.
local FRESH_MS = 6000

local function begin(id)
  local def = byId[id]
  K = scaleOf(id)
  panel(def.w, def.h)
  return def.w, def.h
end

-- Race control (DISC§6.5): the stewards' last words, the track limits
-- counted against the warnings, the penalties still to serve.
function windowRace()
  if not (app and app.job) then return end
  local W, H = begin('race')
  local s = app.state(0)
  label('Race control', 14, 10)
  local limits = app.rules.track_limits
  if limits and s then
    local n = s.excursions
    local color = n > limits.warnings and C.rossoBright or n == limits.warnings and C.yellow or C.muted
    chip(string.format('LIMITS %d/%d', math.min(n, limits.warnings), limits.warnings), W - 12, 8, color)
  end
  -- The last word on two lines if it needs them, the ones before on one,
  -- as many as the window holds.
  local said, now = M.said, app.sim.currentSessionTime
  local y = 34
  for k = 0, 2 do
    local m = said[#said - k]
    if not m then break end
    local size, font = k == 0 and 14 or 12, k == 0 and BOLD or SANS
    local lines = wrap(m.text, size, W - 66, font, k == 0 and 2 or 1)
    local h = #lines * (size + 4)
    if y + h > H - 38 then break end
    if k == 0 and now - m.t < FRESH_MS then rect(3, y - 3, W, y + h + 3, C.fresh) end
    text(clock(m.t), 11, 14, y + 2, C.faint, MONO)
    for n, l in ipairs(lines) do
      text(l, size, 56, y + (n - 1) * (size + 4), k == 0 and C.txt or C.muted, font)
    end
    y = y + h + 8
  end
  if #said == 0 then text('Nothing to report.', 13, 14, 38, C.faint) end
  -- What is still owed: called, not yet served.
  rect(3, H - 34, W, H - 33, C.line)
  local x, y = 14, H - 26
  local function owed(s2, color)
    x = chipFrom(s2, x, y, color)
  end
  if s then
    if s.pending > 0 then owed(s.pending > 1 and ('DRIVE-THROUGH x' .. s.pending) or 'DRIVE-THROUGH', C.rossoBright) end
    for _, sec in ipairs(s.stopAndGo) do owed('STOP-AND-GO ' .. sec .. ' S', C.rossoBright) end
    if (s.dueSeconds or 0) > 0 then owed('+' .. s.dueSeconds .. ' S AT THE FINISH', C.orange) end
  end
  if x == 14 then text('NO PENALTY', 10, 14, y + 2, C.faint, BOLD) end
end

-- Qualifying (DISC§6.5, DISC§13.2): what counts, said before anything else
-- — the best lap, a one-lap qualifying included, which the app does not run
-- yet —, what the pole pays, the player's time and place.
function windowQualifying()
  if not (app and app.job) then return end
  local W = begin('qualifying')
  local kind = app.kind()
  label(kind == 'one_lap_qualifying' and 'One-lap qualifying' or 'Qualifying', 14, 10)
  -- What counts, on a line of its own: next to the title it ran into a
  -- long one (seen in the game).
  -- The one lap Pit Box conducts (`onelap.lua`).
  local one = kind == 'one_lap_qualifying' and app.oneLap and app.oneLap()
  local mine = one and one.mine
  local x = chipFrom(one and 'ONE FLYING LAP' or 'BEST LAP COUNTS', 14, 28, C.yellow)
  local pay = app.pay()
  if pay and #pay.places == 1 then
    chipFrom(string.format('POLE +%g PT', pay.places[1]), x, 28, C.green)
  elseif pay and #pay.places > 1 then
    chipFrom(string.format('POINTS TO P%d', #pay.places), x, 28, C.green)
  end
  local car = ac.getCar(0)
  if not car then return end
  local best = car.bestLapTimeMs or 0
  -- The one lap's own time only: the game's best counts an invalid lap
  -- (seen in the game).
  if one then best = mine and mine.valid and mine.ms or 0 end
  label('Your best', 14, 58)
  text(lapTime(best), 30, 14, 72, best > 0 and C.txt or C.faint, MONO)
  label('Place', 214, 58)
  text(best > 0 and ('P' .. car.racePosition) or '-', 30, 214, 72, C.txt, MONO)
  local pole = nil
  for i = 0, app.sim.carsCount - 1 do
    local c = ac.getCar(i)
    if c and c.racePosition == 1 and (c.bestLapTimeMs or 0) > 0 then pole = c end
  end
  local poleMs = pole and pole.bestLapTimeMs
  if one then poleMs = one.pole end
  label('To pole', 14, 124)
  if mine and mine.phase == 'done' and best <= 0 then
    text('Lap invalid: no time', 16, 14, 140, C.rossoBright)
  elseif best <= 0 then
    text('No time yet', 16, 14, 140, C.faint)
  elseif poleMs and best <= poleMs then
    text('POLE', 18, 14, 138, C.green, BOLD)
  elseif poleMs then
    text('+' .. string.format('%.3f', (best - poleMs) / 1000), 18, 14, 138, C.yellow, MONO)
  end
  -- The one lap: what the player is to do now.
  if not one then return end
  local status, color
  if one.over then
    status, color = 'Every car has run: you can leave', C.green
  elseif mine and mine.phase == 'waiting' then
    status, color = one.first > 0 and string.format('Wait in the pits: your turn after %d car%s', one.first,
      one.first > 1 and 's' or '') or 'Wait in the pits: your turn next', C.yellow
  elseif mine and mine.phase ~= 'done' then
    status, color = 'Your lap: one flying lap, no second chance', C.yellow
  else
    status, color = string.format('Stay: %d car%s still to run', one.left, one.left == 1 and '' or 's'), C.yellow
  end
  text(status, 12, 14, 170, color, BOLD)
end

-- The championship as it would stand if the session ended now (DISC§6.5):
-- each car's points before it, plus what its place pays — the lap led
-- included —, the player's line always shown. A driver category with a
-- table of its own (the independents) says the player's place in it.
local ROWS = 9
function windowStandings()
  if not (app and app.job) then return end
  local W, H = begin('standings')
  label('Championship', 14, 10)
  textRight('IF IT ENDED NOW', 10, W - 12, 10, C.faint, BOLD)
  local ctx = app.job.context.cars
  local pay = app.pay() or { places = {}, lap_led = 0 }
  local rows = {}
  for i = 0, app.sim.carsCount - 1 do
    local car, c = ac.getCar(i), ctx[i + 1]
    if car and c then
      local s = app.state(i)
      local gain = (pay.places[car.racePosition] or 0) + ((s and s.led) and (pay.lap_led or 0) or 0)
      rows[#rows + 1] = { i = i, c = c, total = c.points + gain, gain = gain }
    end
  end
  table.sort(rows, function(a, b)
    if a.total ~= b.total then return a.total > b.total end
    return (a.c.position or 0) < (b.c.position or 0)
  end)
  -- The place before the session: ties share the best (1 + those with more
  -- points). Before any points, no move to show: the order of a tie is
  -- nobody's place (seen in the game, a first round all moving).
  local scored = false
  for _, r in ipairs(rows) do
    r.before = 1
    for _, o in ipairs(rows) do
      if o.c.points > r.c.points then r.before = r.before + 1 end
    end
    scored = scored or r.c.points > 0
  end
  local mine = nil
  for k, r in ipairs(rows) do
    r.place = k
    if r.i == 0 then mine = r end
  end
  local shown = {}
  for k = 1, math.min(ROWS, #rows) do shown[#shown + 1] = rows[k] end
  if mine and mine.place > ROWS then shown[ROWS] = mine end
  local y = 32
  for _, r in ipairs(shown) do
    local me = r.i == 0
    if me then rect(3, y - 2, W, y + 20, C.mine) end
    text(tostring(r.place), 13, 14, y, me and C.txt or C.muted, MONO)
    local moved = r.before - r.place
    if scored and moved ~= 0 then
      text(moved > 0 and '+' .. moved or tostring(moved), 9, 34, y + 3, moved > 0 and C.green or C.rossoBright, MONO)
    end
    -- The game's name for the driver (the livery's for an `Auto` one),
    -- Pit Box's when the game has none.
    local game = ac.getDriverName and ac.getDriverName(r.i)
    local name = me and 'You' or (game and game ~= '' and game) or r.c.name
    text(name, 13, 56, y, me and C.txt or C.txt2, me and BOLD or SANS)
    if r.c.category == 'independent' then
      text('IND', 9, 56 + width(name, 13, me and BOLD or SANS) + 6, y + 3, C.orange, BOLD)
    end
    if r.gain > 0 then textRight('+' .. string.format('%g', r.gain), 11, W - 56, y + 2, C.green, MONO) end
    textRight(string.format('%g', r.total), 13, W - 12, y, me and C.txt or C.txt2, MONO)
    y = y + 22
  end
  -- The player's place in their category's own table.
  if mine and mine.c.category then
    local among, cats = 0, {}
    for _, r in ipairs(rows) do
      cats[r.c.category or ''] = true
      if r.c.category == mine.c.category and r.place <= mine.place then among = among + 1 end
    end
    local several = 0
    for _ in pairs(cats) do several = several + 1 end
    if several > 1 then
      rect(3, H - 26, W, H - 25, C.line)
      label(mine.c.category, 14, H - 19)
      textRight('P' .. among, 13, W - 12, H - 21, C.orange, MONO)
    end
  end
end

-- The pit board (DISC§6.5): the era's own way of telling a driver, shown as
-- the player passes the pits and held a few seconds — no gap on screen the
-- rest of the lap, as there was none in the car. The window stays open and
-- empty between two passes.
local BOARD_MS = 10000
local board = { lap = -1, at = nil }
function windowPitboard()
  if not (app and app.job) then return end
  local car = ac.getCar(0)
  if not car or not board.at or app.sim.currentSessionTime - board.at > BOARD_MS then return end
  local def = byId.pitboard
  K = scaleOf('pitboard')
  local W, H = def.w, def.h
  rect(0, 0, W, H, C.board)
  rect(0, 0, W, 4, C.rosso)
  local lines = { { 'POS', 'P' .. car.racePosition, C.txt } }
  local front, back = app.gapAhead(car), app.gapBehind(car)
  if front then lines[#lines + 1] = { 'AHEAD', '+' .. seconds(front), C.txt } end
  if back then lines[#lines + 1] = { 'BEHIND', '-' .. seconds(back), C.txt } end
  local left = app.lapsLeft(car)
  if left then lines[#lines + 1] = { 'TO GO', 'L' .. left, C.txt } end
  if app.stopDue(car) then lines[#lines + 1] = { '', 'BOX', C.yellow } end
  local y = 12
  for _, l in ipairs(lines) do
    label(l[1], 12, y + 12)
    textRight(l[2], 28, W - 12, y, l[3], MONO)
    y = y + 36
  end
end

-- A pass by the pits, read each frame: the board shows from the line.
function M.passed(car)
  if car.lapCount ~= board.lap then
    if board.lap >= 0 and car.lapCount > board.lap then board.at = app.sim.currentSessionTime end
    board.lap = car.lapCount
  end
end

-- The mandatory stop (DISC§6.1): its window over the race, where the player
-- stands in it, and whether it is made.
function windowStop()
  if not (app and app.job) then return end
  local stop = app.rules.mandatory_stop
  local W, H = begin('stop')
  label('Mandatory stop', 14, 10)
  local car = ac.getCar(0)
  local s = app.state(0)
  if not (stop and car) then return end
  local count = stop.count or 1
  local at, from, to = app.stopAt(car)
  local made = s and s.inside or 0
  local status, color
  if made >= count then
    status, color = 'DONE', C.green
  elseif at and at >= to then
    status, color = 'MISSED', C.rossoBright
  elseif at and at >= from then
    status, color = 'OPEN', C.yellow
  else
    status, color = 'NOT YET', C.muted
  end
  chip(status, W - 12, 8, color)
  local what = stop.from_percent
      and string.format('%d-%d %% of the race', stop.from_percent, stop.to_percent)
    or string.format('from %s to %s', clock(stop.from_ms), clock(stop.to_ms))
  if (stop.min_tyres or 0) > 0 then what = what .. string.format(' · %d tyres', stop.min_tyres) end
  if count > 1 then what = what .. string.format(' · %d/%d made', made, count) end
  text(what, 13, 14, 32, C.txt2)
  -- The race as a bar, the window on it, the player on it.
  local span = stop.from_percent and 1000 or math.max(to * 1.25, 1)
  local x1, x2, y = 14, W - 14, 66
  local function px(v) return x1 + (x2 - x1) * math.min(math.max(v / span, 0), 1) end
  rect(x1, y, x2, y + 8, C.line)
  rect(px(from), y, px(to), y + 8, made >= count and C.bandDone or C.bandOpen)
  if at then rect(px(at) - 1, y - 4, px(at) + 1, y + 12, C.txt) end
end

-- The player's settings (DISC§6.5): the scales and the layout, in the
-- game's own look.
function windowSettings()
  ui.text('Scale of all Pit Box windows')
  local v, changed = ui.slider('##all', store.scale * 100, 50, 200, '%.0f%%')
  if changed then store.scale = v / 100 end
  for _, def in ipairs(WINDOWS) do
    local key = 'scale_' .. def.id
    local own, moved = ui.slider(def.title:gsub('^Pit Box %- ', '') .. '##' .. def.id, store[key] * 100, 50, 200, '%.0f%%')
    if moved then store[key] = own / 100 end
  end
  if ui.checkbox('Open each window while it is needed', store.auto) then store.auto = not store.auto end
  if ui.button('Load the default layout') then
    if app and app.job then M.layout() else store.laid = false end
  end
end

-- `a`: what the referee knows, read by the windows (`pitbox_referee.lua`).
function M.install(a)
  app = a
end

return M
