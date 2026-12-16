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
  scale_pace = 1,
  scale_alert = 1,
  -- A window added after the default layout was laid takes its place once.
  placed_pace = false,
  placed_alert = false,
  -- What the windows show of the period (DISC§6.5): 'driver', what the
  -- driver saw; 'tv', the period's TV moments on top.
  immersion = 'driver',
})

local app = nil

-- The look (`theme.lua`), read by every window: the colours `C`, the fonts,
-- the text sizes `Z`, the margins `L` and `R` and the frame's red edge `A`,
-- set again each frame from the session and the player's choice (`use`).
local theme = require('theme')
local T, C, Z, SANS, BOLD, MONO, L, R, A
local function use(t)
  T, C, Z = t, t.colors, t.size
  SANS, BOLD, MONO = t.fonts.sans, t.fonts.bold, t.fonts.mono
  L, R, A = t.gutter.left, t.gutter.right, t.frame.accent
end
use(theme.pick(nil, 'driver'))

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
  text(s:upper(), Z.label, x, y, color or C.muted, BOLD)
end

-- A chip: a short word in a frame of its colour, from `x`. Returns where
-- the next one starts.
local function chipFrom(s, x, y, color)
  local w = width(s, Z.chip, BOLD) + 12
  rect(x, y, x + w, y + 17, C.shade)
  rect(x, y, x + 2, y + 17, color)
  text(s, Z.chip, x + 7, y + 2, color, BOLD)
  return x + w + 6
end

-- The same, right-aligned at `x`.
local function chip(s, x, y, color)
  chipFrom(s, x - width(s, Z.chip, BOLD) - 12, y, color)
end

-- The panel every window stands on: dark, its left edge in Pit Box red.
local function panel(w, h)
  rect(0, 0, w, h, C.bg)
  rect(0, 0, A, h, C.rosso)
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
  { id = 'pace', title = 'Pit Box - Pace', w = 420, h = 262, at = { 750, 720 }, added = true },
  { id = 'alert', title = 'Pit Box - Alert', w = 560, h = 96, at = { 680, 230 }, added = true },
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

-- The alert in the middle of the screen, for what must not be missed: a
-- queue, so that no message is replaced before it has been shown (seen on
-- the bench: the green flag, the hand-over, lost behind the one before).
-- A penalty ('bad') first, then an obligation ('warn'), then information
-- ('good'), the oldest first in each; one shown at a time, `ALERT_MS`, or
-- `MIN_MS` when a more urgent one waits. `M.alert` is the one shown, its
-- `t` when it was shown.
local ALERT_MS, MIN_MS = 5000, 2000
local RANK = { good = 1, warn = 2, bad = 3 }
local waiting = {}
-- The game's banner replaces the one shown at once: those not yet shown
-- wait their turn, `BANNER_MS` each, as the alerts do.
local BANNER_MS = 6000
local banners, bannerAt = {}, nil

local function now()
  return app and app.sim.currentSessionTime or 0
end

-- How long the one shown has been; nil if none, or if it was shown in an
-- earlier session (the session's clock starts again with each session).
local function shownFor(at)
  if not at then return nil end
  local age = now() - at
  return age >= 0 and age or nil
end

local function alertOn()
  local age = M.alert and shownFor(M.alert.t)
  return age ~= nil and age < ALERT_MS
end

-- The next alert and the next banner, when the one shown has had its time.
local function advance()
  local a = M.alert
  local age = a and shownFor(a.t)
  local urgent = false
  for _, q in ipairs(waiting) do
    if a and RANK[q.level] > RANK[a.level] then urgent = true end
  end
  if not age or age >= ALERT_MS or (urgent and age >= MIN_MS) then
    local best = nil
    for k, q in ipairs(waiting) do
      if not best or RANK[q.level] > RANK[waiting[best].level] then best = k end
    end
    if best then
      local q = table.remove(waiting, best)
      M.alert = { t = now(), text = q.text, level = q.level }
    end
  end
  local since = shownFor(bannerAt)
  if banners[1] and (not since or since >= BANNER_MS) then
    ac.setMessage('Pit Box', table.remove(banners, 1), nil, BANNER_MS / 1000)
    bannerAt = now()
  end
end

-- Whether each window's phase is on: what the session needs shown.
local function wanted(def)
  local kind = app.kind()
  local race = kind == 'race' or kind == 'sprint_race'
  if def.id == 'race' then return race end
  if def.id == 'qualifying' then return kind ~= nil and kind:find('qualifying') ~= nil end
  if def.id == 'standings' then return #app.job.context.cars > 0 and kind ~= 'practice' and kind ~= nil end
  if def.id == 'pitboard' then return race end
  if def.id == 'stop' then return race and app.rules.mandatory_stop ~= nil end
  if def.id == 'pace' then return app.pace() ~= nil end
  if def.id == 'alert' then return alertOn() end
  return false
end

-- A window's place in the default layout, on the player's screen.
local function placeOf(def)
  local sim = app.sim
  return vec2(def.at[1] * (sim.windowWidth or 1920) / 1920, def.at[2] * (sim.windowHeight or 1080) / 1080)
end

-- The default layout: each window at its place, at its scale, open when its
-- phase is on. Laid once every window is found: the game may list them only
-- after the first frames.
function M.layout()
  local found = 0
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      found = found + 1
      a:move(placeOf(def))
      if def.added then store['placed_' .. def.id] = true end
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
  use(theme.pick(app and app.job and app.job.context, store.immersion))
  advance()
  if not store.laid then
    M.layout()
    return
  end
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      if def.added and not store['placed_' .. def.id] then
        a:move(placeOf(def))
        store['placed_' .. def.id] = true
      end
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

-- A message for the player: on the race control window when it is open, else
-- in the game's banner. With a `level` ('bad', 'warn', 'good') it takes the
-- alert window instead of the banner. Either waits its turn (`advance`).
M.lapTime = lapTime

function M.tell(text, level)
  M.said[#M.said + 1] = { t = now(), text = text }
  if level then
    waiting[#waiting + 1] = { text = text, level = level }
    local a = byId.alert.access
    if a and (store.auto or a:visible()) then return advance() end
    -- No alert window to show it: the banner instead.
    table.remove(waiting)
  end
  local race = byId.race.access
  if race and race:visible() then return end
  banners[#banners + 1] = text
  advance()
end

-- How long a fresh message stands out, as the game's banner would.
local FRESH_MS = 6000

local function begin(id)
  local def = byId[id]
  K = scaleOf(id)
  panel(def.w, def.h)
  return def.w, def.h
end

-- A stint ending within this is shown in yellow, as a call to come.
local RELAY_SOON_MS = 3 * 60000

-- What race control's foot lists: every sanction and obligation still on
-- the player, `{ text, colour }`, from the referee's state — never from the
-- messages, which scroll away (seen on the bench: a jump start's time gone).
local function owedItems(s)
  local items = {}
  local function add(t, color) items[#items + 1] = { t, color } end
  -- Over the line, a penalty not served is what Pit Box makes of it: time.
  local car = ac.getCar(0)
  local over = car and car.isRaceFinished
  local dt = app.driveThroughS
  if over then
    if s.pending > 0 then add(string.format('DRIVE-THROUGH NOT SERVED +%d S', s.pending * dt), C.orange) end
    for _, sec in ipairs(s.stopAndGo) do add(string.format('STOP-AND-GO NOT SERVED +%d S', dt + sec), C.orange) end
  else
    if s.pending > 0 then add(s.pending > 1 and ('DRIVE-THROUGH x' .. s.pending) or 'DRIVE-THROUGH', C.rossoBright) end
    for _, sec in ipairs(s.stopAndGo) do add('STOP-AND-GO ' .. sec .. ' S', C.rossoBright) end
  end
  if (s.jumpSeconds or 0) > 0 then add('JUMP START +' .. s.jumpSeconds .. ' S', C.orange) end
  if (s.dueSeconds or 0) > 0 then add('+' .. s.dueSeconds .. ' S AT THE FINISH', C.orange) end
  local stop = app.rules.mandatory_stop
  if stop and s.missedStop then
    add('STOP MISSED', C.rossoBright)
  elseif stop and s.inside < (stop.count or 1) then
    add(string.format('STOP %d/%d DUE', s.inside, stop.count or 1), C.yellow)
  end
  -- Not a penalty yet: what disqualifies at the finish unless done.
  if app.compoundsOwed and app.compoundsOwed() then
    if over then add('2ND COMPOUND MISSED', C.rossoBright) else add('2ND COMPOUND DUE', C.yellow) end
  end
  -- A crew's relay: the stint's time left, who takes the wheel next.
  local relay = not over and app.relay and app.relay()
  if relay then
    local who = 'NEXT: ' .. relay.next:upper()
    if relay.left and relay.left < 0 then
      add('STINT OVER BY ' .. clock(-relay.left) .. ' · ' .. who, C.rossoBright)
    elseif relay.left then
      add('STINT ' .. clock(relay.left) .. ' LEFT · ' .. who, relay.left < RELAY_SOON_MS and C.yellow or C.muted)
    else
      add(who, C.muted)
    end
  end
  return items
end

-- Race control (DISC§6.5): the stewards' last words, the track limits
-- counted against the warnings, what is still owed at its foot — on as many
-- lines as it takes, the words above giving way.
function windowRace()
  if not (app and app.job) then return end
  local W, H = begin('race')
  local s = app.state(0)
  label('Race control', L, 10)
  local limits = app.rules.track_limits
  if limits and s then
    local n = s.excursions
    local color = n > limits.warnings and C.rossoBright or n == limits.warnings and C.yellow or C.muted
    chip(string.format('LIMITS %d/%d', math.min(n, limits.warnings), limits.warnings), W - R, 8, color)
  end
  -- The foot's lines first: the words fill what they leave.
  local rows, x = { {} }, L
  for _, it in ipairs(s and owedItems(s) or {}) do
    local w = width(it[1], Z.chip, BOLD) + 12
    if x + w > W - R and #rows[#rows] > 0 then rows[#rows + 1], x = {}, L end
    table.insert(rows[#rows], it)
    x = x + w + 6
  end
  local foot = H - 34 - (#rows - 1) * 21
  -- The last word on two lines if it needs them, the ones before on one,
  -- as many as the window holds.
  local said, now = M.said, app.sim.currentSessionTime
  local y = 34
  for k = 0, 2 do
    local m = said[#said - k]
    if not m then break end
    local size, font = k == 0 and Z.message or Z.meta, k == 0 and BOLD or SANS
    local lines = wrap(m.text, size, W - 66, font, k == 0 and 2 or 1)
    local h = #lines * (size + 4)
    if y + h > foot - 4 then break end
    if k == 0 and now - m.t < FRESH_MS then rect(A, y - 3, W, y + h + 3, C.fresh) end
    text(clock(m.t), Z.note, L, y + 2, C.faint, MONO)
    for n, l in ipairs(lines) do
      text(l, size, 56, y + (n - 1) * (size + 4), k == 0 and C.txt or C.muted, font)
    end
    y = y + h + 8
  end
  if #said == 0 then text('Nothing to report.', Z.row, L, 38, C.faint) end
  rect(A, foot, W, foot + 1, C.line)
  if #rows[1] == 0 then return text('NO PENALTY', Z.chip, L, foot + 10, C.faint, BOLD) end
  for k, row in ipairs(rows) do
    local cx = L
    for _, it in ipairs(row) do cx = chipFrom(it[1], cx, foot + 8 + (k - 1) * 21, it[2]) end
  end
end

-- Qualifying (DISC§6.5, DISC§13.2): what counts, said before anything else
-- — the best lap, a one-lap qualifying included, which the app does not run
-- yet —, what the pole pays, the player's time and place.
function windowQualifying()
  if not (app and app.job) then return end
  local W = begin('qualifying')
  local kind = app.kind()
  label(kind == 'one_lap_qualifying' and 'One-lap qualifying' or 'Qualifying', L, 10)
  -- What counts, on a line of its own: next to the title it ran into a
  -- long one (seen in the game).
  -- The one lap the player runs alone (`onelap.lua`).
  local one = kind == 'one_lap_qualifying' and app.oneLap and app.oneLap()
  local x = chipFrom(one and 'ONE FLYING LAP' or 'BEST LAP COUNTS', L, 28, C.yellow)
  local pay = app.pay()
  if pay and #pay.places == 1 then
    chipFrom(string.format('POLE +%g PT', pay.places[1]), x, 28, C.green)
  elseif pay and #pay.places > 1 then
    chipFrom(string.format('POINTS TO P%d', #pay.places), x, 28, C.green)
  end
  local car = ac.getCar(0)
  if not car then return end
  -- The time for the grid: a best of two qualifyings counts the first one's
  -- in the second (DISC§9.2), said as such.
  local mine, from = app.gridBest(0)
  local best = mine or 0
  -- The one lap's own time only: the game's best counts an invalid lap
  -- (seen in the game).
  if one then best, from = one.valid and one.ms or 0, nil end
  label(from and ('Your best · ' .. from) or 'Your best', L, 58)
  text(lapTime(best), Z.time, L, 72, best > 0 and C.txt or C.faint, MONO)
  label('Place', 214, 58)
  -- Alone, the player has no place until the others' times are drawn.
  text(best > 0 and not one and ('P' .. app.gridPlace(0)) or '-', Z.time, 214, 72, C.txt, MONO)
  local poleMs = nil
  for i = 0, app.sim.carsCount - 1 do
    local ms = app.gridBest(i)
    if ms and (not poleMs or ms < poleMs) then poleMs = ms end
  end
  -- The one lap: what the player is to do now, in place of the pole.
  if one then
    local status, color = 'One lap out, then one flying lap', C.yellow
    if (one.phase == 'flying' or one.phase == 'ending') and one.cut then
      status, color = 'Lap invalid: no time', C.rossoBright
    elseif one.phase == 'flying' or one.phase == 'ending' then
      status = 'Flying lap: no second chance'
    elseif one.phase == 'done' then
      status, color = one.valid and 'Done: the others\' times come after' or 'Lap invalid: no time',
        one.valid and C.green or C.rossoBright
    end
    text(status, Z.message, L, 130, color, BOLD)
    return
  end
  label('To pole', L, 124)
  if best <= 0 then
    text('No time yet', Z.figure, L, 140, C.faint)
  elseif poleMs and best <= poleMs then
    text('POLE', Z.figureLg, L, 138, C.green, BOLD)
  elseif poleMs then
    text('+' .. string.format('%.3f', (best - poleMs) / 1000), Z.figureLg, L, 138, C.yellow, MONO)
  end
end

-- The championship as it would stand if the session ended now (DISC§6.5):
-- each car's points before it, plus what its place pays — the lap led
-- included —, the player's line always shown. A driver category with a
-- table of its own (the independents) says the player's place in it. A car
-- to be disqualified scores nothing and takes nobody's place: the cars
-- behind it on the road are paid one place up.
local function classified(car)
  if app.disqualified(car.index) then return nil end
  local place = car.racePosition
  for j = 0, app.sim.carsCount - 1 do
    local other = ac.getCar(j)
    if other and other.racePosition < car.racePosition and app.disqualified(j) then place = place - 1 end
  end
  return place
end
local ROWS = 9
function windowStandings()
  if not (app and app.job) then return end
  local W, H = begin('standings')
  label('Championship', L, 10)
  textRight('IF IT ENDED NOW', Z.label, W - R, 10, C.faint, BOLD)
  local ctx = app.job.context.cars
  local pay = app.pay() or { places = {}, lap_led = 0 }
  local rows = {}
  for i = 0, app.sim.carsCount - 1 do
    local car, c = ac.getCar(i), ctx[i + 1]
    if car and c then
      local s = app.state(i)
      local place = classified(car)
      local gain = place and (pay.places[place] or 0) + ((s and s.led) and (pay.lap_led or 0) or 0) or 0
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
    if me then rect(A, y - 2, W, y + 20, C.mine) end
    text(tostring(r.place), Z.row, L, y, me and C.txt or C.muted, MONO)
    local moved = r.before - r.place
    if scored and moved ~= 0 then
      text(moved > 0 and '+' .. moved or tostring(moved), Z.badge, 34, y + 3, moved > 0 and C.green or C.rossoBright, MONO)
    end
    -- The game's name for the driver (the livery's for an `Auto` one),
    -- Pit Box's when the game has none.
    local game = ac.getDriverName and ac.getDriverName(r.i)
    local name = me and 'You' or (game and game ~= '' and game) or r.c.name
    text(name, Z.row, 56, y, me and C.txt or C.txt2, me and BOLD or SANS)
    if r.c.category == 'independent' then
      text('IND', Z.badge, 56 + width(name, Z.row, me and BOLD or SANS) + 6, y + 3, C.orange, BOLD)
    end
    if r.gain > 0 then textRight('+' .. string.format('%g', r.gain), Z.note, W - 56, y + 2, C.green, MONO) end
    textRight(string.format('%g', r.total), Z.row, W - R, y, me and C.txt or C.txt2, MONO)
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
      rect(A, H - 26, W, H - 25, C.line)
      label(mine.c.category, L, H - 19)
      textRight('P' .. among, Z.row, W - R, H - 21, C.orange, MONO)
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
    label(l[1], R, y + 12)
    textRight(l[2], Z.board, W - R, y, l[3], MONO)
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
-- stands in it, and whether it is made — BOX while it is to do in the
-- window, with the laps left to start it, MISSED once the window has closed
-- without it.
function windowStop()
  if not (app and app.job) then return end
  local stop = app.rules.mandatory_stop
  local W, H = begin('stop')
  label('Mandatory stop', L, 10)
  local car = ac.getCar(0)
  local s = app.state(0)
  if not (stop and car) then return end
  local count = stop.count or 1
  local at, from, to = app.stopAt(car)
  local made = s and s.inside or 0
  local status, color
  if made >= count then
    status, color = 'DONE', C.green
  elseif (s and s.missedStop) or (at and at >= to) then
    status, color = 'MISSED', C.rossoBright
  elseif at and at >= from then
    -- To do, the window open: come in, and how long is left to start it.
    local left = app.stopLapsLeft and app.stopLapsLeft(car)
    status, color = 'BOX', C.yellow
    if left then status = left <= 1 and 'BOX · LAST LAP' or string.format('BOX · %d LAPS LEFT', left) end
  else
    status, color = 'NOT YET', C.muted
  end
  chip(status, W - R, 8, color)
  local what = stop.from_percent
      and string.format('%d-%d %% of the race', stop.from_percent, stop.to_percent)
    or string.format('from %s to %s', clock(stop.from_ms), clock(stop.to_ms))
  if (stop.min_tyres or 0) > 0 then what = what .. string.format(' · %d tyres', stop.min_tyres) end
  if count > 1 then what = what .. string.format(' · %d/%d made', made, count) end
  text(what, Z.row, L, 32, C.txt2)
  -- The race as a bar, the window on it, the player on it.
  local span = stop.from_percent and 1000 or math.max(to * 1.25, 1)
  local x1, x2, y = L, W - L, 66
  local function px(v) return x1 + (x2 - x1) * math.min(math.max(v / span, 0), 1) end
  rect(x1, y, x2, y + 8, C.line)
  rect(px(from), y, px(to), y + 8, made >= count and C.bandDone or C.bandOpen)
  if at then rect(px(at) - 1, y - 4, px(at) + 1, y + 12, C.txt) end
end

-- The alert (DISC§6.5): a penalty, a warning or the green, large, a few
-- seconds. The window draws nothing the rest of the time.
function windowAlert()
  if not (app and app.job) or not alertOn() then return end
  local def = byId.alert
  K = scaleOf('alert')
  local a = M.alert
  local color = a.level == 'bad' and C.rossoBright or a.level == 'warn' and C.yellow or C.green
  rect(0, 0, def.w, def.h, C.board)
  rect(0, 0, def.w, 4, color)
  local lines = wrap(a.text, Z.alert, def.w - 2 * L, BOLD, 2)
  for n, l in ipairs(lines) do
    text(l, Z.alert, (def.w - width(l, Z.alert, BOLD)) / 2, def.h / 2 - #lines * 15 + (n - 1) * 30, color, BOLD)
  end
end

-- A gauge from `lo` to `hi`: the good band, and a needle at `at`.
local function meter(y, lo, hi, from, to, at)
  local x1, x2 = L, 420 - L
  local function px(v) return x1 + (x2 - x1) * math.min(math.max((v - lo) / (hi - lo), 0), 1) end
  rect(x1, y, x2, y + 10, C.line)
  rect(px(from), y, px(to), y + 10, C.bandDone)
  rect(px(at) - 2, y - 4, px(at) + 2, y + 14, C.txt)
end

local function nameOf(i)
  local game = ac.getDriverName and ac.getDriverName(i)
  if game and game ~= '' then return game end
  local c = app.job.context.cars[i + 1]
  return c and c.name or 'the car ahead'
end

-- What the player should do now, and how urgent: the pace window's last line.
local function paceHint(p)
  if p.kind == 'pit' then
    if p.over then return 'Too fast: drive-through at the exit', C.rossoBright end
    if p.called then return 'Speeding noted: drive-through at the exit', C.rossoBright end
    return string.format('Pit lane: %d km/h at most', p.target), C.muted
  end
  local formation = p.kind == 'formation'
  if p.ahead then
    local name = nameOf(p.ahead)
    if p.gap < 0 then
      return 'Give the place back to ' .. name .. (formation and ' before the line' or ''), C.rossoBright
    end
    if p.gap < 8 then
      return 'Too close: passing ' .. name .. (formation and ' is a jump start' or ' is a drive-through'), C.yellow
    end
    if p.gap > 30 then return 'Close up: 15 m behind ' .. name, C.yellow end
    return string.format('Hold %d km/h, 15 m behind %s', p.target, name), C.muted
  end
  if formation and p.behind and p.gap > p.most then return 'Too far ahead: this is a jump start', C.rossoBright end
  if formation and p.behind and p.gap > p.most - 15 then return 'Wait for the field', C.yellow end
  if p.kind == 'safety_car' and not p.leads then
    return string.format('Nobody to follow on the track: hold %d km/h', p.target), C.muted
  end
  return string.format('You lead: hold %d km/h', p.target), C.muted
end

-- The pace (DISC§6.5): the speed around the one to hold — the pit lane's limit
-- included —, the gap to the car followed or, leading a file, to the car
-- behind, and what to do about it.
function windowPace()
  if not (app and app.job) then return end
  local p = app.pace()
  if not p then return end
  local W = begin('pace')
  local pit = p.kind == 'pit'
  label(pit and 'Pit lane' or p.kind == 'safety_car' and 'Safety car' or 'Formation lap', L, 10)
  if p.line and p.line > 0 and p.line < 500 then
    chip(string.format('LINE IN %d M', math.floor(p.line / 10) * 10), W - R, 8, C.green)
  end
  label('Speed', L, 34)
  textRight(string.format(pit and 'limit %d km/h' or 'target %d km/h', p.target), Z.meta, W - R, 32, C.muted, MONO)
  local off = math.abs(p.speed - p.target)
  local color = (off <= 3 and C.green) or (off <= 10 and C.yellow) or C.rossoBright
  if pit then color = p.over and C.rossoBright or C.green end
  local speed = string.format('%d', math.floor(p.speed + 0.5))
  text(speed, Z.speed, L, 46, color, MONO)
  text('km/h', Z.meta, L + 8 + width(speed, Z.speed, MONO), 86, C.muted)
  if pit then
    meter(116, p.target - 30, p.target + 30, p.target - 30, p.target, p.speed)
  else
    meter(116, p.target - 20, p.target + 20, p.target - 3, p.target + 3, p.speed)
  end
  if p.ahead then
    label('Behind ' .. nameOf(p.ahead), L, 144)
    textRight(string.format('%d m', math.floor(p.gap + 0.5)), Z.figure, W - R, 140, p.gap < 8 and C.rossoBright or C.txt, MONO)
    meter(166, 0, 30, 10, 20, p.gap)
  elseif p.behind then
    label('Ahead of ' .. nameOf(p.behind), L, 144)
    local over = p.most and p.gap > p.most
    local gap = string.format(p.most and '%d m / %d' or '%d m', math.floor(math.max(0, p.gap) + 0.5), p.most)
    textRight(gap, Z.figure, W - R, 140, over and C.rossoBright or C.txt, MONO)
    if p.most then meter(166, 0, p.most * 1.5, 0, p.most, p.gap) end
  end
  local hint, urgency = paceHint(p)
  rect(L, 194, W - L, 250, C.panel)
  rect(L, 194, L + 2, 250, urgency)
  local lines = wrap(hint, Z.hint, W - 48, BOLD, 2)
  for n, l in ipairs(lines) do
    text(l, Z.hint, L + 12, 222 - #lines * 10 + (n - 1) * 20, urgency == C.muted and C.txt2 or urgency, BOLD)
  end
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
  ui.text('Immersion')
  if ui.radioButton('Driver', store.immersion ~= 'tv') then store.immersion = 'driver' end
  if ui.radioButton('Period TV', store.immersion == 'tv') then store.immersion = 'tv' end
  ui.text('Look: ' .. T.name)
  if ui.button('Load the default layout') then
    if app and app.job then M.layout() else store.laid = false end
  end
end

-- `a`: what the referee knows, read by the windows (`pitbox_referee.lua`).
function M.install(a)
  app = a
end

return M
