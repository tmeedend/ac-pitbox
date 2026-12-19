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

-- What the player was told, with when and at what level (`{ t, text,
-- level }`): the race control window shows the last of it, and so does the
-- test mode's window.
M.said = {}

-- The scales and the layout, kept by CSP between sessions.
local store = ac.storage({
  scale = 1,
  -- The app opens each window while its phase lasts, closes it after.
  auto = true,
  -- The version of the default layout laid: from then on, the player's
  -- own. A new look lays its own once (`LAYOUT`).
  layout = 0,
  scale_race = 1,
  scale_qualifying = 1,
  scale_standings = 1,
  scale_pitboard = 1,
  scale_stop = 1,
  scale_pace = 1,
  scale_alert = 1,
  scale_result = 1,
  -- A window added after the default layout was laid takes its place once.
  placed_pace = false,
  placed_alert = false,
  placed_result = false,
  -- What the windows show of the period (DISC§6.5): 'driver', what the
  -- driver saw; 'tv', the period's TV moments on top.
  immersion = 'driver',
  -- The driver's windows step aside during a TV moment (DISC§6.5).
  tv_hide = true,
})

local app = nil

-- The drawing, at the scale of the window drawn (`P.K`).
local P = require('paint')
local rect, outline, text, width, textRight = P.rect, P.outline, P.text, P.width, P.textRight
local run, figure, figureRight, wrap = P.run, P.figure, P.figureRight, P.wrap

-- The look (`theme.lua`), read by every window: the colours `C`, the fonts,
-- the text sizes `Z`, the margins `G` and the frame `F`, set again each
-- frame from the session and the player's choice (`use`).
local theme = require('theme')
local tv = require('tv')
local T, C, Z, G, F, SANS, STRONG, COND, FIG
local function use(t)
  T, C, Z, G, F = t, t.colors, t.size, t.gutter, t.frame
  SANS, STRONG, COND, FIG = t.fonts.sans, t.fonts.strong, t.fonts.cond, t.fonts.figure
  P.sans, P.figureFont, P.ink = SANS, FIG, C.txt
end
use(theme.pick(nil, 'driver'))

-- A field's name: small capitals, muted.
local function label(s, x, y, color)
  text(s:upper(), Z.label, x, y, color or C.muted, COND)
end

local function labelRight(s, x, y, color)
  textRight(s:upper(), Z.label, x, y, color or C.muted, COND)
end

-- The levels of a message (docs/essais-championnats/ux, the mockup Kit):
-- its name, its colours and how long the alert shows it. A track-limits
-- warning is a warning; a penalty served, a duty done, are cleared; what
-- the stewards say without a level is information.
local LEVEL = {
  info = { name = 'INFO', fill = 'info', ink = 'onInfo', text = 'infoText', ms = 3000, rank = 1 },
  good = { name = 'CLEARED', fill = 'good', ink = 'onGood', text = 'goodText', ms = 3000, rank = 1 },
  warn = { name = 'WARNING', fill = 'warn', ink = 'onWarn', text = 'warnText', ms = 4000, rank = 2 },
  bad = { name = 'PENALTY', fill = 'bad', ink = 'onBad', text = 'badText', ms = 6000, rank = 3 },
}
local function levelOf(level) return LEVEL[level] or LEVEL.info end

-- A chip: a short word on a fill of its colour, from `x`. Returns where the
-- next one starts.
local CHIP_H = 16
local function chip(s, x, y, fill, ink)
  local w = width(s, Z.chip, FIG) + 12
  rect(x, y, x + w, y + CHIP_H, fill, 2)
  text(s, Z.chip, x + 6, y + (CHIP_H - Z.chip * 1.25) / 2, ink, FIG)
  return x + w + 6
end

-- The same, right-aligned at `x`.
local function chipRight(s, x, y, fill, ink)
  chip(s, x - width(s, Z.chip, FIG) - 12, y, fill, ink)
end

-- A tag: what is still owed, outlined in its colour. Returns its width;
-- draws nothing without `y`.
local TAG_H = 19
local function tag(s, x, y, color)
  local w = width(s, Z.note, COND) + 14
  if y then
    outline(x, y, x + w, y + TAG_H, color, 2, 1.5)
    text(s, Z.note, x + 7, y + (TAG_H - Z.note * 1.25) / 2, color, COND)
  end
  return w
end

-- The frame every window stands on: the dark body, the header band with the
-- red bevel and the title in spaced capitals — or, for what must be seen at
-- once, the whole band in `band`'s colour.
local function frame(w, h, title, band)
  rect(0, 0, w, h, C.bg, F.round)
  rect(0, 0, w, F.header, band or C.header, F.round)
  local x = G.side
  if not band then
    local b = F.bevel
    ui.drawQuadFilled(vec2(0, 0), vec2(b * P.K, 0), vec2(b * 0.55 * P.K, F.header * P.K), vec2(0, F.header * P.K), P.faded(C.mark))
    x = b + 8
  end
  run(title:upper(), Z.title, x, (F.header - Z.title * 1.25) / 2, C.txt, COND, T.track)
end

-- What the header says on its right, at `W`'s edge.
local function aside(s, W, color)
  textRight(s, Z.aside, W - G.side, (F.header - Z.aside * 1.25) / 2, color or C.txt2, COND)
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

-- The windows, as the manifest names them, their width at scale 1 — their
-- height is what they draw (`fit`) —, and where the default layout puts
-- them: `at` an edge of the screen (`t`op or `b`ottom, then `l`eft, `c`entre
-- or `r`ight) and the distance from it on a 1920 × 1080 screen, brought to
-- the player's. Each stays whole on the screen at any scale (`keep`).
local WINDOWS = {
  { id = 'race', title = 'Pit Box - Race control', w = 420, h = 120, at = { 'tc', 0, 18 } },
  { id = 'qualifying', title = 'Pit Box - Qualifying', w = 270, h = 150, at = { 'tl', 18, 300 } },
  { id = 'standings', title = 'Pit Box - Championship', w = 250, h = 200, at = { 'tr', 18, 18 } },
  { id = 'pitboard', title = 'Pit Box - Pit board', w = 250, h = 190, at = { 'tr', 18, 300 } },
  { id = 'stop', title = 'Pit Box - Pit stop', w = 282, h = 140, at = { 'tl', 18, 300 } },
  -- Above the horizon, from its foot: a taller pace grows upwards.
  { id = 'pace', title = 'Pit Box - Pace', w = 300, h = 140, at = { 'bc', 0, 620 }, added = true },
  -- Under race control, wherever race control is (`follow`).
  { id = 'alert', title = 'Pit Box - Alert', w = 300, h = 90, at = { 'tc', 0, 170 }, added = true },
  -- Once the player is over the line, from the car (the period's TV shows
  -- its own while the player watches).
  -- At the foot of the right edge, under the pit board: over no other
  -- window of the default layout up to 167 % (`placeOf`).
  { id = 'result', title = 'Pit Box - Result', w = 380, h = 220, at = { 'br', 18, 40 }, added = true },
}
-- The windows away during a TV moment and back, at their place, when the
-- camera comes back to the car (`store.tv_hide`): every one but the alert
-- and the result, which the TV replaces (its band, its sheet).
local AWAY = { race = true, qualifying = true, standings = true, pitboard = true, stop = true, pace = true }
local FADE_MS = 300
local byId = {}
for _, def in ipairs(WINDOWS) do byId[def.id] = def end
local LAYOUT = 2

local function scaleOf(id)
  return store.scale * (store['scale_' .. id] or 1)
end

-- The size a window takes on the screen: what it drew last, at its scale.
local function sizeOf(def)
  return vec2(def.wNow or def.w, def.hNow or def.h) * scaleOf(def.id)
end

-- What a window drew takes its height (and the alert its width too).
local function fit(id, h, w)
  byId[id].hNow = math.ceil(h)
  if w then byId[id].wNow = math.ceil(w) end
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
-- ('info', 'good'), the oldest first in each; one shown at a time, as long
-- as its level says (`LEVEL`), or `MIN_MS` when a more urgent one waits. `M.alert` is the one shown, its
-- `t` when it was shown.
local MIN_MS = 2000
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
  return age ~= nil and age < levelOf(M.alert.level).ms
end

-- What cannot wait for the end of a TV moment (DISC§6.5): a penalty, a
-- flag, the safety car, a call to the box. The rest waits in line.
local FLAGS = { 'Safety car', 'Caution', 'Green flag', 'Formation lap' }
local function urgent(q)
  if q.level == 'bad' or q.text:find('box', 1, true) then return true end
  for _, f in ipairs(FLAGS) do
    if q.text:find(f, 1, true) == 1 then return true end
  end
  return false
end

-- The broadcast band's words: short, in capitals; the player's own after a
-- tile "YOU", a flag for everyone without it.
local SHORT = {
  { '^Stop%-and%-go: stop (%d+) s.*$', '%1 s stop-go' },
  { '^Speeding in the pit lane.*$', 'drive-through · pit speeding' },
  { '^Drive%-through: (.+)$', 'drive-through · %1' },
  { '^Track limits: %+(%d+) s.*$', '+%1 s track limits' },
  { '^Jump start: %+(%d+) s.*$', '+%1 s jump start' },
  { '^Driving time: (.+)$', '%1' },
}
local function bandOf(q)
  for _, f in ipairs(FLAGS) do
    if q.text:find(f, 1, true) == 1 then return { text = q.text:match('^([^:]+)'):upper(), you = false } end
  end
  for _, s in ipairs(SHORT) do
    local said, n = q.text:gsub(s[1], s[2])
    if n > 0 then return { text = said:upper(), you = true } end
  end
  return { text = q.text:gsub(': ', ' · '):upper(), you = true }
end

-- The next alert and the next banner, when the one shown has had its time.
-- During a TV moment only what cannot wait is shown, in the broadcast's
-- band (`tv.lua`); an alert that can wait, on screen when the moment
-- comes, goes back to the head of the line.
local function advance()
  local moment = tv.moment()
  local a = M.alert
  if moment and a and alertOn() and not urgent(a) then
    table.insert(waiting, 1, { text = a.text, level = a.level })
    M.alert, a = nil, nil
  end
  local age = a and shownFor(a.t)
  local sooner = false
  for _, q in ipairs(waiting) do
    if a and levelOf(q.level).rank > levelOf(a.level).rank and (not moment or urgent(q)) then sooner = true end
  end
  if not age or age >= levelOf(a.level).ms or (sooner and age >= MIN_MS) then
    local best = nil
    for k, q in ipairs(waiting) do
      if (not moment or urgent(q)) and (not best or levelOf(q.level).rank > levelOf(waiting[best].level).rank) then
        best = k
      end
    end
    if best then
      local q = table.remove(waiting, best)
      M.alert = { t = now(), text = q.text, level = q.level }
      if moment then
        local band = bandOf(q)
        band.t, band.ms = now(), levelOf(q.level).ms
        tv.band = band
      end
    end
  end
  local since = shownFor(bannerAt)
  if banners[1] and (not since or since >= BANNER_MS) then
    ac.setMessage('Pit Box', table.remove(banners, 1), nil, BANNER_MS / 1000)
    bannerAt = now()
  end
end

-- Whether a session pays points: a qualifying that pays nothing shows no
-- projected table, which would only repeat the race's.
local function paysPoints()
  local pay = app.pay()
  if not pay then return false end
  for _, p in ipairs(pay.places or {}) do
    if p > 0 then return true end
  end
  return (pay.lap_led or 0) > 0
end

-- Whether each window's phase is on: what the session needs shown.
local function wanted(def)
  local kind = app.kind()
  local race = kind == 'race' or kind == 'sprint_race'
  local qualifying = kind ~= nil and kind:find('qualifying') ~= nil
  if def.id == 'race' then return race end
  if def.id == 'qualifying' then return qualifying end
  if def.id == 'standings' then
    return #app.job.context.cars > 0 and kind ~= 'practice' and kind ~= nil and (not qualifying or paysPoints())
  end
  -- Over the line, nothing more to drive by: the result takes their place.
  local over = race and ac.getCar(0).isRaceFinished
  if def.id == 'pitboard' then return race and not over end
  if def.id == 'stop' then return race and app.rules.mandatory_stop ~= nil end
  if def.id == 'pace' then return app.pace() ~= nil and not over end
  if def.id == 'alert' then return alertOn() and not tv.moment() end
  -- Never with the period's sheet, which shows while the player watches.
  if def.id == 'result' then return tv.result() ~= nil and not tv.moment() end
  return false
end

local function screen()
  local sim = app.sim
  return sim.windowWidth or 1920, sim.windowHeight or 1080
end

-- A window's place in the default layout, at `size`, on the player's screen.
local function placeOf(def, size)
  local W, H = screen()
  local edge, dx, dy = def.at[1], def.at[2] * W / 1920, def.at[3] * H / 1080
  local side = edge:sub(2)
  local x = side == 'l' and dx or side == 'r' and W - dx - size.x or (W - size.x) / 2 + dx
  local y = edge:sub(1, 1) == 't' and dy or H - dy - size.y
  return vec2(x, y)
end

-- A window resized from `old` to `new` keeps the screen edge it is nearest
-- to — a window on the right grows to the left, one in the middle from its
-- centre, one in the lower half upwards —, and stays whole on the screen.
local function keep(a, old, new)
  local W, H = screen()
  local p = a:position()
  local x, y = p.x, p.y
  local mid = p.x + old.x / 2
  if mid > W * 2 / 3 then
    x = p.x + old.x - new.x
  elseif mid > W / 3 then
    x = p.x + (old.x - new.x) / 2
  end
  if p.y + old.y / 2 > H / 2 then y = p.y + old.y - new.y end
  x = math.min(math.max(x, 0), math.max(W - new.x, 0))
  y = math.min(math.max(y, 0), math.max(H - new.y, 0))
  if x ~= p.x or y ~= p.y then a:move(vec2(x, y)) end
end

-- The alert centred under race control while race control shows, else at
-- its own place.
local function follow(a, size)
  local race = byId.race.access
  if race and race:visible() then
    local W = screen()
    local r, rs = race:position(), race:size()
    a:move(vec2((W - size.x) / 2, r.y + rs.y + 10))
  else
    a:move(placeOf(byId.alert, size))
  end
end

-- The last lap to start the mandatory stop, in its window and not made: the
-- band says it while the stop window is away.
local function boxThisLap()
  local stop = app.rules.mandatory_stop
  local car, s = ac.getCar(0), app.state(0)
  local kind = app.kind()
  if not (stop and car and s) or (kind ~= 'race' and kind ~= 'sprint_race') then return false end
  if (s.inside or 0) >= (stop.count or 1) or s.missedStop then return false end
  local at, from, to = app.stopAt(car)
  if not (at and at >= from and at < to) then return false end
  local n = app.stopLapsLeft and app.stopLapsLeft(car)
  return n ~= nil and n <= 1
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
      local size = sizeOf(def)
      a:move(placeOf(def, size))
      if def.added then store['placed_' .. def.id] = true end
      a:resize(size)
      a:setVisible(wanted(def))
      def.open, def.size = wanted(def), size
    end
  end
  store.layout = found == #WINDOWS and LAYOUT or 0
end

-- A driving window during a TV moment: hidden as the moment comes if it
-- showed, shown back as it ends — at the place it had, the player's
-- choice kept — fading in. Its phase is not followed meanwhile.
local function away(def, a, on)
  local moment = store.tv_hide and tv.moment()
  if moment and not def.away then
    def.away, def.wasShown = true, a:visible()
    if def.wasShown then a:setVisible(false) end
  elseif not moment and def.away then
    def.away = false
    if def.wasShown and (not store.auto or on) then a:setVisible(true) end
    def.fadeAt = now()
  end
end

-- Each frame: the windows opened and closed with their phase — at its
-- change only, so that a window the player closed stays closed until the
-- next —, resized to what they drew at their scale, kept on the screen.
function M.update()
  lookFor = math.max(0, lookFor - 1)
  use(theme.pick(app and app.job and app.job.context, store.immersion))
  tv.update(T)
  tv.boxNow = app ~= nil and app.job ~= nil and tv.moment() and boxThisLap()
  advance()
  if store.layout ~= LAYOUT then
    M.layout()
    return
  end
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      local size = sizeOf(def)
      if def.added and not store['placed_' .. def.id] then
        a:move(placeOf(def, size))
        store['placed_' .. def.id] = true
      end
      local on = wanted(def)
      if AWAY[def.id] then away(def, a, on) end
      if not def.away then
        if store.auto and on ~= def.open then a:setVisible(on) end
        def.open = on
      end
      if not def.size or size.x ~= def.size.x or size.y ~= def.size.y then
        a:resize(size)
        keep(a, def.size or size, size)
        def.size = size
      end
      if def.id == 'alert' and on then follow(a, size) end
    end
  end
end

-- A message for the player: on the race control window when it is open, else
-- in the game's banner. With a `level` ('bad', 'warn', 'good', 'info') it
-- takes the alert window instead of the banner. Either waits its turn
-- (`advance`).
M.lapTime = lapTime

function M.tell(text, level)
  M.said[#M.said + 1] = { t = now(), text = text, level = level }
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

-- A window's frame, at its scale; returns its width and where its body
-- starts.
local function begin(id, title, band)
  local def = byId[id]
  P.K = scaleOf(id)
  local since = def.fadeAt and now() - def.fadeAt
  P.alpha = since and since >= 0 and since < FADE_MS and since / FADE_MS or 1
  frame(def.wNow or def.w, def.hNow or def.h, title, band)
  return def.wNow or def.w, F.header + G.gap
end

-- A stint ending within this is shown in amber, as a call to come.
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
    if s.pending > 0 then add(string.format('DRIVE-THROUGH NOT SERVED +%d S', s.pending * dt), C.badText) end
    for _, sec in ipairs(s.stopAndGo) do add(string.format('STOP-AND-GO NOT SERVED +%d S', dt + sec), C.badText) end
  else
    if s.pending > 0 then add(s.pending > 1 and ('DRIVE-THROUGH x' .. s.pending) or 'DRIVE-THROUGH', C.badText) end
    for _, sec in ipairs(s.stopAndGo) do add('STOP-AND-GO ' .. sec .. ' S', C.badText) end
  end
  if (s.jumpSeconds or 0) > 0 then add('JUMP START +' .. s.jumpSeconds .. ' S', C.badText) end
  if (s.dueSeconds or 0) > 0 then add('+' .. s.dueSeconds .. ' S AT THE FINISH', C.badText) end
  local stop = app.rules.mandatory_stop
  if stop and s.missedStop then
    add('STOP MISSED', C.badText)
  elseif stop and s.inside < (stop.count or 1) then
    add(string.format('STOP %d/%d DUE', s.inside, stop.count or 1), C.warnText)
  end
  -- Not a penalty yet: what disqualifies at the finish unless done.
  if app.compoundsOwed and app.compoundsOwed() then
    if over then add('2ND COMPOUND MISSED', C.badText) else add('2ND COMPOUND DUE', C.warnText) end
  end
  -- A crew's relay: the stint's time left, who takes the wheel next.
  local relay = not over and app.relay and app.relay()
  if relay then
    local who = 'NEXT: ' .. relay.next:upper()
    if relay.left and relay.left < 0 then
      add('STINT OVER BY ' .. clock(-relay.left) .. ' · ' .. who, C.badText)
    elseif relay.left then
      add('STINT ' .. clock(relay.left) .. ' LEFT · ' .. who, relay.left < RELAY_SOON_MS and C.warnText or C.muted)
    else
      add(who, C.muted)
    end
  end
  return items
end

-- Race control (DISC§6.5): the stewards' last words, each with its level,
-- the track limits counted against the warnings, what is still owed at its
-- foot; as tall as what it says.
function windowRace()
  if not (app and app.job) then return end
  local W, y = begin('race', 'Race control')
  local s = app.state(0)
  local x = G.side
  local limits = app.rules.track_limits
  if limits and s then
    local n = s.excursions
    local fill, ink = C.idle, C.onIdle
    if n > limits.warnings then
      fill, ink = C.bad, C.onBad
    elseif n == limits.warnings then
      fill, ink = C.warn, C.onWarn
    end
    chipRight(string.format('LIMITS %d/%d', math.min(n, limits.warnings), limits.warnings), W - G.side,
      (F.header - CHIP_H) / 2, fill, ink)
  end
  -- The last word on two lines if it needs them, the two before on one.
  local said, now = M.said, app.sim.currentSessionTime
  if #said == 0 then
    text('Nothing to report.', Z.body, x, y + 2, C.faint)
    y = y + 22
  end
  for k = 0, 2 do
    local m = said[#said - k]
    if not m then break end
    local lv = levelOf(m.level)
    local size, font = k == 0 and Z.message or Z.body, k == 0 and STRONG or SANS
    local tx = x + 34 + width(lv.name, Z.chip, FIG) + 12 + 8
    local lines = wrap(m.text, size, W - G.side - tx, font, k == 0 and 2 or 1)
    local step = size * 1.3
    local h = math.max(#lines * step, CHIP_H) + 8
    if k == 0 and now - m.t < FRESH_MS then
      local c = C[lv.fill]
      rect(0, y - 3, W, y + h - 3, rgbm(c.r, c.g, c.b, 0.16))
    end
    figure(clock(m.t), Z.note, x, y + 2, k == 0 and C.txt2 or C.muted, SANS)
    chip(lv.name, x + 34, y, C[lv.fill], C[lv.ink])
    for n, l in ipairs(lines) do
      text(l, size, tx, y + (n - 1) * step + (CHIP_H - size * 1.25) / 2, k == 0 and C.txt or C.txt2, font)
    end
    y = y + h
  end
  rect(0, y, W, y + 1, C.line)
  y = y + 1 + G.gap
  local items = s and owedItems(s) or {}
  if #items == 0 then
    label('No penalty', x, y + 3, C.faint)
    return fit('race', y + 18 + G.gap)
  end
  -- PENDING, then the tags, on as many lines as they take.
  label('Pending', x, y + 4)
  local first = x + width('PENDING', Z.label, COND) + 8
  local tx = first
  for _, it in ipairs(items) do
    local w = tag(it[1], 0, nil, it[2])
    if tx + w > W - G.side and tx > first then tx, y = first, y + TAG_H + 4 end
    tag(it[1], tx, y, it[2])
    tx = tx + w + 6
  end
  fit('race', y + TAG_H + G.gap + 2)
end

-- Where the player's lap stands in a qualifying: out lap, flying, valid or
-- not — `{ text, fill, ink }` chips.
local function lapChips(car, s, one)
  local function c(t, level) local lv = LEVEL[level] return { t, C[lv.fill], C[lv.ink] } end
  if one then
    if one.phase == 'flying' or one.phase == 'ending' then
      return { c('FLYING LAP', 'info'), one.cut and c('INVALID', 'bad') or c('VALID', 'good') }
    elseif one.phase == 'done' then
      return { one.valid and c('VALID', 'good') or c('INVALID', 'bad') }
    end
    return { c('OUT LAP', 'info') }
  end
  if car.isInPitlane then return { { 'IN THE PITS', C.idle, C.onIdle } } end
  if s and s.outLapOf == car.lapCount then return { c('OUT LAP', 'info') } end
  return { c('FLYING LAP', 'info'), (s and s.invalidLap == car.lapCount) and c('INVALID', 'bad') or c('VALID', 'good') }
end

-- Qualifying (DISC§6.5, DISC§13.2): the session's time left, where the
-- player's lap stands, the time for the grid and the place, what counts —
-- the best lap, or the one lap — and what the pole pays.
function windowQualifying()
  if not (app and app.job) then return end
  local kind = app.kind()
  -- The one lap the player runs alone (`onelap.lua`).
  local one = kind == 'one_lap_qualifying' and app.oneLap and app.oneLap()
  local W, y = begin('qualifying', kind == 'one_lap_qualifying' and 'One-lap qualifying' or 'Qualifying')
  local x = G.side
  local left = app.sim.sessionTimeLeft
  if left and left > 0 then aside(clock(left) .. ' LEFT', W) end
  local car = ac.getCar(0)
  if not car then return end
  local cx = x
  for _, ch in ipairs(lapChips(car, app.state(0), one)) do cx = chip(ch[1], cx, y, ch[2], ch[3]) end
  y = y + CHIP_H + G.gap
  -- The time for the grid: a best of two qualifyings counts the first one's
  -- in the second (DISC§9.2), said as such.
  local mine, from = app.gridBest(0)
  local best = mine or 0
  -- The one lap's own time only: the game's best counts an invalid lap
  -- (seen in the game).
  if one then best, from = one.valid and one.ms or 0, nil end
  label(from and ('Your best · ' .. from) or 'Your best', x, y)
  labelRight('Place', W - G.side, y)
  y = y + 13
  figure(lapTime(best), Z.big, x, y, best > 0 and C.txt or C.faint)
  -- Alone, the player has no place until the others' times are drawn.
  if best > 0 and not one then
    local of = ' / ' .. app.sim.carsCount
    local ow = run(of, Z.body, 0, 0, nil, FIG)
    figure(of, Z.body, W - G.side - ow, y + Z.big - Z.body * 1.4, C.muted)
    figureRight('P' .. app.gridPlace(0), Z.big, W - G.side - ow, y, C.txt)
  else
    figureRight('-', Z.big, W - G.side, y, C.faint)
  end
  y = y + Z.big * 1.2
  -- The one lap: what the player is to do now, in place of the pole.
  if one then
    local status, color = 'One lap out, then one flying lap', C.warnText
    if (one.phase == 'flying' or one.phase == 'ending') and one.cut then
      status, color = 'Lap invalid: no time', C.badText
    elseif one.phase == 'flying' or one.phase == 'ending' then
      status = 'Flying lap: no second chance'
    elseif one.phase == 'done' then
      status, color = one.valid and 'Done: the others\' times come after' or 'Lap invalid: no time',
        one.valid and C.goodText or C.badText
    end
    text(status, Z.body, x, y, color, STRONG)
  else
    local poleMs = nil
    for i = 0, app.sim.carsCount - 1 do
      local ms = app.gridBest(i)
      if ms and (not poleMs or ms < poleMs) then poleMs = ms end
    end
    label('To pole', x, y + 2)
    local vx = x + width('TO POLE', Z.label, COND) + 10
    if best <= 0 then
      text('No time yet', Z.body, vx, y, C.faint)
    elseif poleMs and best <= poleMs then
      text('POLE', Z.body, vx, y, C.goodText, STRONG)
    elseif poleMs then
      figure('+' .. string.format('%.3f', (best - poleMs) / 1000), Z.body + 2, vx, y - 1, C.warnText)
    end
  end
  y = y + Z.body * 1.3 + G.gap
  -- What counts, and what the pole pays.
  local rule = one and 'ONE FLYING LAP' or 'BEST LAP COUNTS'
  local tx = x + tag(rule, x, y, C.warnText) + 6
  local pay = app.pay()
  if pay and #pay.places == 1 then
    tag(string.format('POLE +%g PT', pay.places[1]), tx, y, C.goodText)
  elseif pay and #pay.places > 1 then
    tag(string.format('POINTS TO P%d', #pay.places), tx, y, C.goodText)
  end
  fit('qualifying', y + TAG_H + G.gap + 2)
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
  local W, y = begin('standings', 'Championship')
  aside('if it ended now', W, C.muted)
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
  local x = G.side
  for _, r in ipairs(shown) do
    local me = r.i == 0
    if me then rect(0, y - 2, W, y + 18, C.mine) end
    figure(tostring(r.place), Z.body, x, y, me and C.txt or C.muted, me and STRONG or SANS)
    local moved = r.before - r.place
    if scored and moved ~= 0 then
      text(moved > 0 and '+' .. moved or tostring(moved), Z.label, x + 20, y + 2, moved > 0 and C.goodText or C.badText, FIG)
    end
    -- The game's name for the driver (the livery's for an `Auto` one),
    -- Pit Box's when the game has none.
    local game = ac.getDriverName and ac.getDriverName(r.i)
    local name = me and 'You' or (game and game ~= '' and game) or r.c.name
    local font = me and STRONG or SANS
    text(name, Z.body, x + 42, y, me and C.txt or C.txt2, font)
    if r.c.category == 'independent' then
      text('IND', Z.label, x + 42 + width(name, Z.body, font) + 6, y + 2, C.infoText, FIG)
    end
    if r.gain > 0 then textRight('+' .. string.format('%g', r.gain), Z.note, W - G.side - 30, y + 1, C.goodText, COND) end
    figureRight(string.format('%g', r.total), Z.body, W - G.side, y, me and C.txt or C.txt2, me and STRONG or SANS)
    y = y + 20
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
      rect(0, y + 2, W, y + 3, C.line)
      label(mine.c.category, x, y + 9)
      figureRight('P' .. among, Z.body, W - G.side, y + 7, C.infoText)
      y = y + 26
    end
  end
  fit('standings', y + G.gap)
end

-- The pit board (DISC§6.5): what the pit wall tells the driver, shown as
-- the player passes the pits and held a few seconds — the gaps of that
-- pass, as a board shows them, closing or not on the one before. The
-- window stays open and empty between two passes.
local BOARD_MS = 10000
local board = { lap = -1, at = nil }
function windowPitboard()
  if not (app and app.job) then return end
  local car = ac.getCar(0)
  if not car or not board.at or app.sim.currentSessionTime - board.at > BOARD_MS then return end
  local W, y = begin('pitboard', 'Pit board')
  local x = G.side
  local left = app.lapsLeft(car)
  if left then
    local laps = car.lapCount + left
    aside(string.format('LAP %d / %d', math.min(car.lapCount + 1, laps), laps), W)
  end
  local function cell(name, value, right, size, color, unit)
    if right then
      labelRight(name, W - G.side, y)
      figureRight(value, size, W - G.side, y + 12, color or C.txt)
    else
      label(name, x, y)
      local w = figure(value, size, x, y + 12, color or C.txt)
      if unit then figure(unit, Z.body, x + w, y + 12 + size - Z.body * 1.4, C.muted) end
    end
  end
  cell('Position', 'P' .. car.racePosition, false, Z.board, nil, ' / ' .. app.sim.carsCount)
  if left then cell('Laps left', tostring(left), true, Z.board) end
  y = y + 12 + Z.board * 1.05 + 6
  local front, back = board.front, board.back
  if front then
    local closing = board.before and front < board.before
    cell('To P' .. (car.racePosition - 1), seconds(front), false, Z.boardSmall, closing and C.goodText or C.txt,
      closing and ' closing' or nil)
  end
  if back then cell('P' .. (car.racePosition + 1) .. ' behind', seconds(back), true, Z.boardSmall) end
  if front or back then y = y + 12 + Z.boardSmall * 1.1 + 4 end
  if app.stopDue(car) then
    rect(x, y + 4, W - G.side, y + 34, C.warn, 2)
    local bw = run('BOX', Z.boardSmall, 0, 0, nil, FIG, 0.2)
    run('BOX', Z.boardSmall, (W - bw) / 2, y + 19 - Z.boardSmall * 0.62, C.onWarn, FIG, 0.2)
    y = y + 38
  end
  fit('pitboard', y + G.gap + 4)
end

-- A pass by the pits, read each frame: the board shows from the line, the
-- gaps of that moment.
function M.passed(car)
  if car.lapCount ~= board.lap then
    if board.lap >= 0 and car.lapCount > board.lap then
      board.at = app.sim.currentSessionTime
      board.before = board.front
      board.front, board.back = app.gapAhead(car), app.gapBehind(car)
    end
    board.lap = car.lapCount
  end
end

-- The mandatory stop (DISC§6.1): BOX and the laps left to start it while
-- the window is open, when it opens before, counted or missed after; the
-- race as a bar with the window and the player on it.
function windowStop()
  if not (app and app.job) then return end
  local stop = app.rules.mandatory_stop
  local car = ac.getCar(0)
  local s = app.state(0)
  if not (stop and car) then return end
  local W, y = begin('stop', 'Mandatory stop')
  local x = G.side
  local count = stop.count or 1
  local at, from, to = app.stopAt(car)
  local made = s and s.inside or 0
  -- The race in laps, when the window is a share of it.
  local left = app.lapsLeft(car)
  local laps = stop.from_percent and left and car.lapCount + left or nil
  local function lapOf(v) return math.floor(v * laps / 1000) + 1 end
  local state, fill, ink
  local big = Z.big * 0.8
  if made >= count then
    state, fill, ink = 'DONE', C.good, C.onGood
    figure('Stop counted', big, x, y, C.goodText)
  elseif (s and s.missedStop) or (at and at >= to) then
    state, fill, ink = 'MISSED', C.bad, C.onBad
    figure('Penalty at the finish', big, x, y, C.badText)
  elseif at and at >= from then
    -- To do, the window open: come in, and how long is left to start it.
    local n = app.stopLapsLeft and app.stopLapsLeft(car)
    if n and n <= 1 then
      state, fill, ink = 'LAST LAP', C.warn, C.onWarn
      rect(x, y, W - G.side, y + big * 1.25, C.warn, 2)
      local bw = run('BOX THIS LAP', big, 0, 0, nil, FIG, 0.12)
      run('BOX THIS LAP', big, (W - bw) / 2, y + big * 0.05, C.onWarn, FIG, 0.12)
    else
      state, fill, ink = 'OPEN', C.warn, C.onWarn
      local bw = run('BOX', big, x, y, C.warnText, FIG, 0.08)
      if n then text(string.format('within %d laps', n), Z.message, x + bw + 8, y + big - Z.message * 1.3, C.txt, STRONG) end
    end
  else
    state, fill, ink = 'NOT YET', C.idle, C.onIdle
    local n = laps and lapOf(from) - car.lapCount - 1
    figure(n and string.format('Opens in %d lap%s', n, n == 1 and '' or 's') or ('Opens at ' .. clock(from)), big, x, y,
      C.txt)
  end
  chipRight(state, W - G.side, (F.header - CHIP_H) / 2, fill, ink)
  y = y + big * 1.35
  local what = stop.from_percent
      and string.format('%d-%d %% of the race', stop.from_percent, stop.to_percent)
    or string.format('from %s to %s', clock(stop.from_ms), clock(stop.to_ms))
  if (stop.min_tyres or 0) > 0 then what = what .. string.format(' · %d tyres', stop.min_tyres) end
  if count > 1 then what = what .. string.format(' · %d/%d made', made, count) end
  text(what, Z.body, x, y, C.txt2)
  y = y + Z.body * 1.3 + 12
  -- The race as a bar, the window on it, the player on it, each named under.
  local span = stop.from_percent and 1000 or math.max(to * 1.25, 1)
  local x1, x2 = x, W - G.side
  local function px(v) return x1 + (x2 - x1) * math.min(math.max(v / span, 0), 1) end
  rect(x1, y, x2, y + 9, C.track, 2)
  rect(px(from), y, px(to), y + 9, made >= count and C.bandDone or C.bandOpen)
  rect(px(from) - 1, y - 4, px(from) + 1, y + 13, C.warn)
  rect(px(to) - 1, y - 4, px(to) + 1, y + 13, C.warn)
  if at then
    rect(px(at) - 3, y - 6, px(at) + 3, y + 15, C.bg, 2)
    rect(px(at) - 2, y - 5, px(at) + 2, y + 14, C.white, 2)
  end
  y = y + 19
  -- Each mark under its place on the bar, the player's a line lower when
  -- it would run into the window's.
  local function span(s, v, font)
    local w = width(s, Z.note, font)
    local left = math.min(math.max(px(v) - w / 2, x1), x2 - w)
    return left, left + w
  end
  local marks = {
    { laps and ('Lap ' .. lapOf(from)) or clock(from), from, C.warnText, SANS },
    { laps and ('Lap ' .. lapOf(to)) or clock(to), to, C.warnText, SANS },
  }
  local rows = 1
  for _, m in ipairs(marks) do
    local l = span(m[1], m[2], m[4])
    text(m[1], Z.note, l, y, m[3], m[4])
  end
  if at then
    local you = laps and ('You · lap ' .. (car.lapCount + 1)) or ('You · ' .. clock(at))
    local l, r = span(you, at, STRONG)
    local row = 0
    for _, m in ipairs(marks) do
      local ml, mr = span(m[1], m[2], m[4])
      if l < mr + 6 and r > ml - 6 then row = 1 end
    end
    text(you, Z.note, l, y + row * Z.note * 1.3, C.txt, STRONG)
    rows = rows + row
  end
  fit('stop', y + rows * Z.note * 1.3 + G.gap)
end

-- The alert (DISC§6.5): a penalty, a warning, a duty done or a word of the
-- stewards, as long as its level says, centred, as wide as its words: its
-- level and subject above, the words large. The window draws nothing the
-- rest of the time.
local ALERT_MAX = 600
function windowAlert()
  if not (app and app.job) or not alertOn() then return end
  P.K, P.alpha = scaleOf('alert'), 1
  local a = M.alert
  local lv = levelOf(a.level)
  -- "Track limits: +5 s": the subject above, the rest large.
  local subject, words = a.text:match('^([^:]+): (.+)$')
  if not subject or #subject > 28 then subject, words = nil, a.text end
  local kicker = lv.name .. (subject and (' · ' .. subject:upper()) or '')
  local lines = wrap(words, Z.alert, ALERT_MAX - 2 * 28, FIG, 2)
  local kw = run(kicker, Z.kicker, 0, 0, nil, FIG, 0.14)
  local w = kw
  for _, l in ipairs(lines) do w = math.max(w, width(l, Z.alert, FIG)) end
  local W = math.max(w + 2 * 28, 220)
  local H = 4 + 10 + Z.kicker * 1.4 + #lines * Z.alert * 1.1 + 12
  rect(0, 0, W, H, C.bg, F.round)
  rect(0, 0, W, 4, C[lv.fill])
  run(kicker, Z.kicker, (W - kw) / 2, 12, C[lv.text], FIG, 0.14)
  local y = 12 + Z.kicker * 1.4
  for _, l in ipairs(lines) do
    text(l, Z.alert, (W - width(l, Z.alert, FIG)) / 2, y, C.txt, FIG)
    y = y + Z.alert * 1.1
  end
  fit('alert', H, W)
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
    if p.over then return 'Too fast: drive-through at the exit', C.badText end
    if p.called then return 'Speeding noted: drive-through at the exit', C.badText end
    return string.format('Pit lane: %d km/h at most', p.target), C.muted
  end
  local formation = p.kind == 'formation'
  if p.ahead then
    local name = nameOf(p.ahead)
    if p.gap < 0 then
      return 'Give the place back to ' .. name .. (formation and ' before the line' or ''), C.badText
    end
    if p.gap < 8 then
      return 'Too close: passing ' .. name .. (formation and ' is a jump start' or ' is a drive-through'), C.warnText
    end
    if p.gap > 30 then return 'Close up: 15 m behind ' .. name, C.warnText end
    return string.format('Hold %d km/h, 15 m behind %s', p.target, name), C.muted
  end
  if formation and p.behind and p.gap > p.most then return 'Too far ahead: this is a jump start', C.badText end
  if formation and p.behind and p.gap > p.most - 15 then return 'Wait for the field', C.warnText end
  if p.kind == 'safety_car' and not p.leads then
    return string.format('Nobody to follow on the track: hold %d km/h', p.target), C.muted
  end
  return string.format('You lead: hold %d km/h', p.target), C.muted
end

-- The pace (DISC§6.5): the speed against the one to hold — the pit lane's
-- limit included —, the gap to the car followed or, leading a file, to the
-- car behind, and what to do about it. Over the pit lane's limit, the whole
-- header goes red.
function windowPace()
  if not (app and app.job) then return end
  local p = app.pace()
  if not p then return end
  local pit = p.kind == 'pit'
  local name = pit and 'Pit lane' or p.kind == 'safety_car' and 'Safety car' or 'Formation lap'
  local fast = pit and p.over
  local W, y = begin('pace', fast and (name .. ' · too fast') or name, fast and C.mark or nil)
  local x = G.side
  local said = string.format(pit and 'LIMIT %d KM/H' or 'TARGET %d KM/H', p.target)
  if p.line and p.line > 0 and p.line < 500 then
    said = string.format('LINE IN %d M · ', math.floor(p.line / 10) * 10) .. said
  end
  aside(said, W, fast and C.white or C.txt2)
  local off = math.abs(p.speed - p.target)
  local color, fill = C.goodText, C.good
  if off > 10 then
    color, fill = C.badText, C.bad
  elseif off > 3 then
    color, fill = C.warnText, C.warn
  end
  if pit then color, fill = p.over and C.badText or C.goodText, p.over and C.bad or C.good end
  local speed = string.format('%d', math.floor(p.speed + 0.5))
  local sw = figure(speed, Z.huge, x, y - 4, color)
  text('km/h', Z.body, x + sw + 6, y + Z.huge - Z.body * 1.9, C.txt2)
  -- The gap, on the right of the speed.
  if p.ahead then
    labelRight('Behind ' .. nameOf(p.ahead), W - G.side, y + 4)
    figureRight(string.format('%d m', math.floor(p.gap + 0.5)), Z.big * 0.75, W - G.side, y + 16,
      p.gap < 8 and C.badText or C.txt)
  elseif p.behind then
    labelRight('Ahead of ' .. nameOf(p.behind), W - G.side, y + 4)
    local over = p.most and p.gap > p.most
    local gap = string.format(p.most and '%d m / %d' or '%d m', math.floor(math.max(0, p.gap) + 0.5), p.most)
    figureRight(gap, Z.big * 0.75, W - G.side, y + 16, over and C.badText or C.txt)
  end
  y = y + Z.huge * 1.05
  -- The bar is the speed, the white line the one to hold, at two thirds.
  local x1, x2 = x, W - G.side
  local function px(v) return x1 + (x2 - x1) * math.min(math.max(v / (p.target * 1.5), 0), 1) end
  rect(x1, y, x2, y + 9, C.track, 2)
  rect(x1, y, px(p.speed), y + 9, fill, 2)
  rect(px(p.target) - 1.5, y - 4, px(p.target) + 1.5, y + 13, C.white)
  y = y + 9 + G.gap + 4
  local hint, urgency = paceHint(p)
  rect(x, y, x + 2, y + 2 * Z.body * 1.3, urgency == C.muted and C.line or urgency)
  local lines = wrap(hint, Z.body, W - 2 * G.side - 10, STRONG, 2)
  for n, l in ipairs(lines) do
    text(l, Z.body, x + 10, y + (n - 1) * Z.body * 1.3, urgency == C.muted and C.txt2 or urgency, STRONG)
  end
  fit('pace', y + 2 * Z.body * 1.3 + G.gap)
end

-- The final result from the car (DISC§6.5): as the period's TV sheet, in
-- the windows' look — the first six and the player, the winner's time and
-- the gaps, what Pit Box adds and the points the place pays.
function windowResult()
  local r = app and app.job and tv.result()
  if not r then return end
  local W, y = begin('result', 'Final result')
  aside(r.laps .. ' LAPS', W)
  local x = G.side
  for _, row in ipairs(r.rows) do
    local me = row.i == 0
    if me then rect(0, y - 2, W, y + 18, C.mine) end
    figure(tostring(row.place), Z.body, x, y, me and C.txt or C.muted, me and STRONG or SANS)
    text(me and 'You' or nameOf(row.i), Z.body, x + 28, y, me and C.txt or C.txt2, me and STRONG or SANS)
    local fig = tv.figureOf(row)
    figureRight(row.gap and ('+' .. fig) or fig, Z.body, W - G.side, y, me and C.txt or C.txt2, me and STRONG or SANS)
    y = y + 20
  end
  rect(0, y + 4, W, y + 5, C.line)
  y = y + 12
  text(r.verdict, Z.body, x, y, C.txt2)
  figureRight(string.format('+%g PTS', r.points), Z.message, W - G.side, y - 1, C.goodText)
  fit('result', y + Z.body * 1.3 + G.gap)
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
  if ui.checkbox('Hide my windows during TV', store.tv_hide) then store.tv_hide = not store.tv_hide end
  ui.text('Look: ' .. T.name)
  if ui.button('Load the default layout') then
    if app and app.job then M.layout() else store.layout = 0 end
  end
end

-- The period TV moments, on the whole screen (`tv.lua`; the manifest's
-- `[UI_CALLBACKS]`). CSP's own Lua apps name the callback on `script`.
function script.fullscreenTV()
  tv.draw()
end

-- `a`: what the referee knows, read by the windows (`pitbox_referee.lua`).
function M.install(a)
  app = a
  tv.install(a)
end

return M
