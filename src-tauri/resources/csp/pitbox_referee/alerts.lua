-- What the Pit Box app tells the player (DISC§6.5): the alert in the middle
-- of the screen, a queue by level; the game's banner only when there is no
-- alert window to show it; and during a TV moment, only what cannot wait, in the
-- broadcast's band (`tv.lua`). The windows show it (`windows.lua`).

local tv = require('tv')
local lex = require('lexicon')

local A = {}

-- What the player was told, with when and at what level (`{ t, text,
-- level }`): the race control window shows the last of it, and so does the
-- test mode's window.
A.said = {}

-- What the referee exposes (`pitbox_referee.lua`), and where the windows
-- stand: `where.alert()`, the alert window shows what it is given;
-- `where.race()`, race control is open and lists each message.
local app, where = nil, nil
function A.install(a, w)
  app, where = a, w
end

-- The levels of a message (docs/essais-championnats/ux, the mockup Kit):
-- its name, its colours and how long the alert shows it. A track-limits
-- warning is a warning; a penalty served, a duty done, are cleared; what
-- the stewards say without a level is information.
A.LEVEL = {
  info = { name = 'INFO', fill = 'info', ink = 'onInfo', text = 'infoText', ms = 3000, rank = 1 },
  good = { name = 'CLEARED', fill = 'good', ink = 'onGood', text = 'goodText', ms = 3000, rank = 1 },
  warn = { name = 'WARNING', fill = 'warn', ink = 'onWarn', text = 'warnText', ms = 4000, rank = 2 },
  bad = { name = 'PENALTY', fill = 'bad', ink = 'onBad', text = 'badText', ms = 6000, rank = 3 },
}
function A.levelOf(level) return A.LEVEL[level] or A.LEVEL.info end
local levelOf = A.levelOf

-- The alert in the middle of the screen, for what must not be missed: a
-- queue, so that no message is replaced before it has been shown (seen on
-- the bench: the green flag, the hand-over, lost behind the one before).
-- A penalty ('bad') first, then an obligation ('warn'), then information
-- ('info', 'good'), the oldest first in each; one shown at a time, as long
-- as its level says (`LEVEL`), or `MIN_MS` when a more urgent one waits. `A.shown` is the one shown, its
-- `t` when it was shown.
local MIN_MS = 2000
local waiting = {}
-- The game's banner replaces the one shown at once: those not yet shown
-- wait their turn, `BANNER_MS` each, as the alerts do.
local BANNER_MS = 6000
local banners, bannerAt = {}, nil

-- The session's clock, which every time here is on.
function A.now()
  return app and app.sim.currentSessionTime or 0
end
local now = A.now

-- How long the one shown has been; nil if none, or if it was shown in an
-- earlier session (the session's clock starts again with each session).
local function shownFor(at)
  if not at then return nil end
  local age = now() - at
  return age >= 0 and age or nil
end

function A.on()
  local age = A.shown and shownFor(A.shown.t)
  return age ~= nil and age < levelOf(A.shown.level).ms
end

-- What cannot wait for the end of a TV moment (DISC§6.5): what the referee
-- gave its band's words (`A.tell`). The rest waits in line.
local function urgent(q) return q.band ~= nil end

-- The band's words: in capitals, the player's own after a tile "YOU".
local function bandOf(q)
  return { text = q.band.said:upper(), you = not q.band.all }
end

-- The next alert and the next banner, when the one shown has had its time.
-- During a TV moment only what cannot wait is shown, in the broadcast's
-- band (`tv.lua`); an alert that can wait, on screen when the moment
-- comes, goes back to the head of the line.
function A.advance()
  local moment = tv.moment()
  local a = A.shown
  if moment and a and A.on() and not urgent(a) then
    table.insert(waiting, 1, { text = a.text, level = a.level, band = a.band })
    A.shown, a = nil, nil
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
      A.shown = { t = now(), text = q.text, level = q.level, band = q.band }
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

-- A message for the player, kept in race control's list. With a `level`
-- ('bad', 'warn', 'good', 'info') it takes the alert window; without one too,
-- as information, unless race control is open and shows it. The game's banner,
-- of neither our look nor the period's, only without an alert window. Either
-- waits its turn (`A.advance`). With a `band`, `{ said, all }`, it cannot wait for the end of
-- a TV moment and shows there in the broadcast's band.
function A.tell(text, level, band)
  text = lex.say(text)
  if band then band = { said = lex.say(band.said), all = band.all } end
  A.said[#A.said + 1] = { t = now(), text = text, level = level }
  if not level and where.race() then return end
  if where.alert() then
    waiting[#waiting + 1] = { text = text, level = level, band = band }
    return A.advance()
  end
  if where.race() then return end
  banners[#banners + 1] = text
  A.advance()
end

return A
