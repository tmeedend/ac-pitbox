-- Where the Pit Box app's windows stand on the game's screen and when they
-- open (DISC§6.5): each at its place in the default layout, at its scale,
-- open while its phase lasts, kept whole on the screen, away during a TV
-- moment. `windows.lua` draws them.

local alerts = require('alerts')
local tv = require('tv')
local theme = require('theme')
local now = alerts.now

local L = {}

-- What the referee exposes (`pitbox_referee.lua`), and the player's
-- settings, kept by CSP (`windows.lua`'s `store`).
local app, store = nil, nil
-- Whether the pit board has something to show now.
local boardShows = nil
function L.install(a, s, shows)
  app, store, boardShows = a, s, shows
end

-- The windows, as the manifest names them, their width at scale 1 — their
-- height is what they draw (`fit`) —, and where the default layout puts
-- them: `at` an edge of the screen (`t`op or `b`ottom, then `l`eft, `c`entre
-- or `r`ight) and the distance from it on a 1920 × 1080 screen, brought to
-- the player's. Each stays whole on the screen at any scale (`keep`).
L.WINDOWS = {
  { id = 'race', title = 'Pit Box - Race control', w = 420, h = 120, at = { 'tc', 0, 18 } },
  { id = 'qualifying', title = 'Pit Box - Qualifying', w = 270, h = 150, at = { 'tl', 18, 300 } },
  { id = 'standings', title = 'Pit Box - Championship', w = 250, h = 200, at = { 'tr', 18, 18 } },
  { id = 'pitboard', title = 'Pit Box - Pit board', w = 250, h = 190, at = { 'tr', 18, 300 } },
  { id = 'stop', title = 'Pit Box - Pit stop', w = 282, h = 140, at = { 'tl', 18, 300 } },
  -- Above the horizon, from its foot: a taller pace grows upwards. In the pit
  -- lane, on the right under the pit board (`pitAt`): its limit hid the road.
  { id = 'pace', title = 'Pit Box - Pace', w = 300, h = 140, at = { 'bc', 0, 620 }, pitAt = { 'br', 18, 270 }, added = true },
  -- Under race control, wherever race control is (`follow`).
  { id = 'alert', title = 'Pit Box - Alert', w = 300, h = 90, at = { 'tc', 0, 170 }, added = true },
  -- Once the player is over the line, from the car (the period's TV shows
  -- its own while the player watches).
  -- At the foot of the right edge, under the pit board: over no other
  -- window of the default layout at 100 %, the default scale (`placeOf`).
  { id = 'result', title = 'Pit Box - Result', w = 380, h = 220, at = { 'br', 18, 40 }, added = true },
  -- One line at the foot of the screen, the whole race.
  { id = 'strip', title = 'Pit Box - Race strip', w = 902, h = 56, at = { 'bc', 0, 18 }, added = true },
}
-- The windows away during a TV moment and back, at their place, when the
-- camera comes back to the car (`store.tv_hide`): every one but the alert
-- and the result, which the TV replaces (its band, its sheet). The race
-- strip goes whatever the setting: the TV gives the same.
local AWAY = { race = true, qualifying = true, standings = true, pitboard = true, stop = true, pace = true, strip = true }
local FADE_MS = 300
-- How opaque a window draws now: below 1 while it fades back in.
function L.alphaOf(def)
  local since = def.fadeAt and now() - def.fadeAt
  return since and since >= 0 and since < FADE_MS and since / FADE_MS or 1
end
L.byId = {}
local WINDOWS, byId = L.WINDOWS, L.byId
for _, def in ipairs(WINDOWS) do byId[def.id] = def end
local LAYOUT = 2

function L.scaleOf(id)
  return store.scale * (store['scale_' .. id] or 1)
end

-- The size a window takes on the screen: what it drew last, at its scale.
local scaleOf = L.scaleOf
local function sizeOf(def)
  return vec2(def.wNow or def.w, def.hNow or def.h) * scaleOf(def.id)
end

-- The game caps a FIXED_SIZE window at its manifest's size: past 100 % it
-- stayed small and its text was cut (seen in the game). Its limits first.
-- It also brings it back to that size each frame: a size asked once shows
-- for one frame, so `L.update` asks it at every one (seen in the game).
local function resize(def, a, size)
  if ac.setWindowSizeConstraints then ac.setWindowSizeConstraints(def.id, size, size) end
  a:resize(size)
end

-- What a window drew takes its height (and the alert its width too).
function L.fit(id, h, w)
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

-- The championship's reminder in the race (DISC§6.5): ten seconds from the
-- line, every so many laps (`store.standings_every`, 0 for never).
local REMINDER_MS = 10000
local line = {}
local function reminded(car)
  if car.lapCount ~= line.lap then
    line.at = line.lap and car.lapCount > line.lap and now() or nil
    line.lap = car.lapCount
  end
  local every, done = store.standings_every, car.lapCount - app.formation()
  return every > 0 and done > 0 and done % every == 0 and line.at ~= nil and now() - line.at < REMINDER_MS
end

-- When a race leaves the player time to read the championship: on the grid, in
-- the pit lane, neutralised, over the line, and the reminder.
local function standingsTime(car)
  local due = reminded(car)
  local slow = app.neutralised()
  return due or not app.sim.isSessionStarted or car.isInPitlane or car.isRaceFinished
    or slow ~= nil and slow ~= 'yellow'
end

-- The race strip: from the season's first live gaps in the car, or as the
-- player chose.
local function stripOn()
  return store.strip == 'always' or store.strip ~= 'never' and theme.liveGaps(app.job.context)
end

-- Whether each window's phase is on: what the session needs shown.
local function wanted(def)
  local kind = app.kind()
  local race = kind == 'race' or kind == 'sprint_race'
  local qualifying = kind ~= nil and kind:find('qualifying') ~= nil
  -- On demand: the alert says each message as it comes.
  if def.id == 'race' then return false end
  if def.id == 'qualifying' then return qualifying end
  if def.id == 'standings' then
    if #app.job.context.cars == 0 or kind == 'practice' or kind == nil then return false end
    if race then return standingsTime(ac.getCar(0)) end
    return not qualifying or paysPoints()
  end
  -- Over the line, nothing more to drive by: the result takes their place.
  local over = race and ac.getCar(0).isRaceFinished
  if def.id == 'strip' then
    return race and not over and app.sim.isSessionStarted and app.neutralised() ~= 'formation' and stripOn()
  end
  if def.id == 'pitboard' then
    if not race or over then
      def.shut = nil
      return false
    end
    -- The strip says the same, all the time. Between two passes, no window
    -- left empty; closed by the player, it stays so until the race ends.
    local strip = byId.strip.access
    return boardShows() and not def.shut and not (strip and strip:visible())
  end
  if def.id == 'stop' then return race and app.rules.mandatory_stop ~= nil and not over end
  if def.id == 'pace' then return app.pace() ~= nil and not over end
  if def.id == 'alert' then return alerts.on() and not tv.moment() end
  -- Never with the period's sheet, which shows while the player watches.
  if def.id == 'result' then return tv.result() ~= nil and not tv.moment() end
  return false
end

local function screen()
  local sim = app.sim
  return sim.windowWidth or 1920, sim.windowHeight or 1080
end

-- `x`, `y` brought back so that a window of `size` is whole on the screen.
local function whole(x, y, size)
  local W, H = screen()
  return vec2(math.min(math.max(x, 0), math.max(W - size.x, 0)), math.min(math.max(y, 0), math.max(H - size.y, 0)))
end

-- A window's place in the default layout, at `size`, on the player's screen.
local function placeOf(def, size)
  local W, H = screen()
  local at = def.inPit and def.pitAt or def.at
  local edge, dx, dy = at[1], at[2] * W / 1920, at[3] * H / 1080
  local side = edge:sub(2)
  local x = side == 'l' and dx or side == 'r' and W - dx - size.x or (W - size.x) / 2 + dx
  local y = edge:sub(1, 1) == 't' and dy or H - dy - size.y
  return whole(x, y, size)
end

-- A window put at its place in the default layout, and known to be there.
local function place(def, a, size)
  def.put, def.still = placeOf(def, size), 0
  a:move(def.put)
  store['home_' .. def.id] = true
end

-- A window seen elsewhere than where the layout put it was moved by the
-- player: from then on its place is theirs. Not judged before it has shown a
-- few frames, for the game to have moved it.
local SETTLED = 10
local function watchMoved(def, a)
  if not (def.put and store['home_' .. def.id] and a:visible()) then return end
  def.still = def.still + 1
  local p = a:position()
  if def.still > SETTLED and math.abs(p.x - def.put.x) + math.abs(p.y - def.put.y) > 4 then
    store['home_' .. def.id] = false
  end
end

-- A window the player moved, resized from `old` to `new`, keeps the screen
-- edge it is nearest to — a window on the right grows to the left, one in the
-- middle from its centre, one in the lower half upwards —, and stays whole on
-- the screen.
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
  local at = whole(x, y, new)
  if at.x ~= p.x or at.y ~= p.y then a:move(at) end
end

-- The pace changes place with what it shows, the pit lane's limit or the
-- pace held on the track, unless the player moved it.
local function followPace(def, a, size)
  local p = app.pace()
  local inPit = p ~= nil and p.kind == 'pit'
  if not p or inPit == (def.inPit or false) then return end
  def.inPit = inPit
  if store['home_' .. def.id] then place(def, a, size) end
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

-- The default layout: each window at its place, at its scale, open when its
-- phase is on. Laid once every window is found: the game may list them only
-- after the first frames.
function L.layout()
  local found = 0
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      found = found + 1
      local size = sizeOf(def)
      place(def, a, size)
      if def.added then store['placed_' .. def.id] = true end
      resize(def, a, size)
      a:setVisible(wanted(def))
      def.open, def.size = wanted(def), size
    end
  end
  store.layout = found == #WINDOWS and LAYOUT or 0
end

-- A window during a TV moment: hidden as the moment comes if it
-- showed, shown back as it ends — at the place it had, the player's
-- choice kept — fading in. Its phase is not followed meanwhile.
local function away(def, a, on)
  local moment = (store.tv_hide or def.id == 'strip') and tv.moment()
  if moment and not def.away then
    def.away, def.wasShown = true, a:visible()
    if def.wasShown then a:setVisible(false) end
  elseif not moment and def.away then
    def.away = false
    -- `def.open` is still the phase of when the moment came: shown out of it,
    -- the window was the player's own to open.
    if def.wasShown and (not store.auto or on or def.asked or not def.open) then a:setVisible(true) end
    def.fadeAt = now()
  end
end

-- The player's key for a window (`windows.lua`): shown, or hidden.
function L.toggle(id)
  local a = accessOf(byId[id])
  if a and not byId[id].away then a:setVisible(not a:visible()) end
end

-- Each frame: the windows opened and closed with their phase — at its
-- change only, so that a window the player closed stays closed until the
-- next, and one they had opened before it stays open
-- after —, resized to what they drew at their scale, kept on the screen.
function L.update()
  lookFor = math.max(0, lookFor - 1)
  if store.layout ~= LAYOUT then
    L.layout()
    return
  end
  for _, def in ipairs(WINDOWS) do
    local a = accessOf(def)
    if a then
      local size = sizeOf(def)
      if def.added and not store['placed_' .. def.id] then
        place(def, a, size)
        store['placed_' .. def.id] = true
      end
      if def.id == 'pace' then followPace(def, a, size) end
      if def.id == 'pitboard' and store.auto and def.open and not def.away and not a:visible() then def.shut = true end
      local on = wanted(def)
      if AWAY[def.id] then away(def, a, on) end
      if not def.away then
        if store.auto and on ~= def.open then
          if on then def.asked = def.open == false and a:visible() end
          if on or not def.asked then a:setVisible(on) end
        end
        def.open = on
      end
      resize(def, a, size)
      if not def.size or size.x ~= def.size.x or size.y ~= def.size.y then
        if store['home_' .. def.id] then place(def, a, size) else keep(a, def.size or size, size) end
        def.size = size
      end
      -- The alert follows race control, never the player's to place.
      if def.id == 'alert' then
        if on then follow(a, size) end
      else
        watchMoved(def, a)
      end
    end
  end
end


return L
