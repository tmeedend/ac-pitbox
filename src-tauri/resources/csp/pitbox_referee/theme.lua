-- The look of the Pit Box windows in the game (docs/SPEC-disciplines.md
-- DISC§6.5): colours, fonts, text sizes, margins and the frame, in one table
-- every window reads — no window writes a colour or a size of its own. The
-- table is chosen from the season's discipline and year, as the windows
-- themselves are chosen from its rules, and can change between two frames.

local M = {}

local function hex(h, a)
  return rgbm(tonumber(h:sub(1, 2), 16) / 255, tonumber(h:sub(3, 4), 16) / 255, tonumber(h:sub(5, 6), 16) / 255, a or 1)
end

-- The fonts shipped with the app (`fonts/`, Barlow under the SIL Open Font
-- License): CSP finds a weight among the files of the folder.
local FONTS = './fonts'
local function barlow(family, weight)
  return ui.DWriteFont(family, FONTS):weight(weight)
end

-- The default look, a broadcast's today (docs/essais-championnats/ux, the
-- mockups Main and Kit, at 0.64 of their 1920 × 1080): a dark body, a header
-- band with a red bevel before the title, one colour per level of message.
local MODERN = {
  colors = {
    bg = hex('0b0c10', 0.92),
    header = hex('17181e'),
    line = hex('26272e'),
    track = hex('2a2b33'),
    txt = hex('f3f3f5'),
    txt2 = hex('c9cad1'),
    muted = hex('a9aab3'),
    faint = hex('6b6c75'),
    white = hex('ffffff'),
    -- The red of the frame's bevel, and of a header gone red.
    mark = hex('e1251b'),
    -- The four levels, each in a fill, a text colour on dark and the text
    -- colour on its fill; `idle` a state not yet in force.
    info = hex('4ca8ff'),
    infoText = hex('7cc0ff'),
    onInfo = hex('07131f'),
    warn = hex('ffb81c'),
    warnText = hex('ffc94d'),
    onWarn = hex('1a1406'),
    bad = hex('e1251b'),
    badText = hex('ff6b60'),
    onBad = hex('ffffff'),
    good = hex('2fd47a'),
    goodText = hex('5be197'),
    onGood = hex('06180e'),
    idle = hex('4a4c56'),
    onIdle = hex('f3f3f5'),
    -- Under the player's line, and the bands of the stop window.
    mine = hex('e1251b', 0.28),
    bandOpen = hex('ffb81c', 0.55),
    bandDone = hex('2fd47a', 0.55),
    -- The pit board of a period without radio: black, white letters.
    board = hex('000000', 0.94),
  },
  fonts = {
    sans = barlow('Barlow', ui.DWriteFont.Weight.Regular),
    strong = barlow('Barlow', ui.DWriteFont.Weight.SemiBold),
    cond = barlow('Barlow Condensed', ui.DWriteFont.Weight.SemiBold),
    figure = barlow('Barlow Condensed', ui.DWriteFont.Weight.Bold),
  },
  -- Text sizes by what the text is, at scale 1.
  size = {
    title = 14, -- a window's title, in spaced capitals
    aside = 12, -- what the header says on its right
    chip = 10,
    label = 10, -- a field's name
    note = 11, -- a message's time, a bar's marks
    body = 13, -- a sentence, a line of a table
    message = 15, -- the last message
    big = 36, -- BOX, a lap time
    huge = 46, -- the speed
    kicker = 12, -- the alert's level and subject
    alert = 30, -- the alert's words
    board = 40, -- the pit board's figures
    boardSmall = 28,
  },
  -- The window's inner margin, and the space between two blocks.
  gutter = { side = 10, gap = 8 },
  -- The frame: the header band's height, the bevel's width, the corners.
  frame = { header = 28, bevel = 14, round = 3 },
  -- The spacing of the capitals of a title, a share of their size.
  track = 0.08,
}

-- Without an era to respect, the bodies let the road show through: black, half
-- opaque, as the apps installed beside ours draw theirs.
local CLEAR = setmetatable({ bg = hex('000000', 0.5), header = hex('000000', 0.4) }, { __index = MODERN.colors })

-- The period TV moments (docs/essais-championnats/ux, the mockups
-- TV1994Duel, TV1994Results and TV8493, at their 1920 × 1080): pieces of
-- our own in the codes of the period's broadcasts — never a logo, a brand
-- or the copy of a real one. Condensed capitals, bands on the picture.
local cond = function(weight) return barlow('Barlow Condensed', weight) end
local BROADCAST = {
  -- Yellow tiles numbered, names on a translucent night-blue band, live
  -- gaps in yellow.
  gp_1994 = {
    colors = {
      tile = hex('f3c21a'),
      onTile = hex('121212'),
      band = hex('0a163a', 0.72),
      order = hex('0a163a', 0.62),
      sheet = hex('080e22', 0.66),
      name = hex('ffffff'),
      number = hex('8fd3e0'),
      figure = hex('f3c21a'),
      soft = hex('d9dce3'),
      rule = hex('f3c21a'),
      ruleSoft = hex('f3c21a', 0.5),
    },
    tiles = true,
  },
  -- Before live gaps: white letters on black bands, the places in yellow,
  -- the filmed driver's place in a white square.
  gp_1984 = {
    colors = {
      tile = hex('ffffff'),
      onTile = hex('111111'),
      band = hex('000000', 0.62),
      order = hex('000000', 0.5),
      sheet = hex('000000', 0.62),
      name = hex('ffffff'),
      number = hex('d6d8dd'),
      figure = hex('ffffff'),
      place = hex('f3c21a'),
      soft = hex('d6d8dd'),
      rule = hex('ffffff', 0.8),
      ruleSoft = hex('ffffff', 0.35),
    },
    tiles = false,
  },
  -- Today's (`tvmodern.lua`): a timing tower on dark panels, race control's
  -- band in yellow, the fastest lap in violet.
  modern = {
    colors = {
      tile = hex('ffffff'),
      onTile = hex('0e0f14'),
      band = hex('0e0f14', 0.9),
      order = hex('0e0f14', 0.86),
      disc = hex('0e0f14'),
      sheet = hex('0e0f14', 0.86),
      name = hex('ffffff'),
      number = hex('a9aab3'),
      figure = hex('ffffff'),
      soft = hex('d6d8dd'),
      rule = hex('e1251b'),
      ruleSoft = hex('ffffff', 0.25),
      flag = hex('f2c230'),
      onFlag = hex('111111'),
      closing = hex('19a35f'),
      fastest = hex('7b2cf0'),
      fastestText = hex('c9a6ff'),
    },
    tiles = true,
    modern = true,
  },
}
for _, b in pairs(BROADCAST) do
  b.fonts = { name = cond(ui.DWriteFont.Weight.Bold), soft = cond(ui.DWriteFont.Weight.SemiBold) }
end

-- The eras whose look differs from the default, by discipline: `to`, the
-- last season of the era (docs/essais-championnats/ux, the reference of the
-- period HUDs: a Grand Prix driver had no gap on screen before 1994, and TV
-- showed none live before then).
local ERAS = {
  grand_prix = {
    { to = 1993, id = 'gp_1984', name = 'Grand Prix to 1993' },
    { to = 2003, id = 'gp_1994', name = 'Grand Prix 1994-2003' },
  },
}

-- The era of a season, nil for the default look.
function M.era(discipline, season)
  if not season then return nil end
  for _, e in ipairs(ERAS[discipline] or {}) do
    if season <= e.to then return e end
  end
  return nil
end

-- The first season whose television is today's, in every discipline: the one
-- after the last era above. An older season without an era has none yet.
local MODERN_TV = 2004

-- The first season a driver reads live gaps in the car, by radio or on a
-- screen, for the race strip (docs/essais-championnats/ux, the reference of
-- the period HUDs): before it, the pit board alone. Karting never does.
local LIVE_GAPS = {
  grand_prix = 1994, stock_car = 1975, american_openwheel = 1975, touring = 2000, gt = 2003, prototypes = 2003,
  sport_prototypes = 2003, karting = math.huge,
}
function M.liveGaps(context)
  local season = context and context.season or 9999
  return season >= (LIVE_GAPS[context and context.discipline] or 1994)
end

local chosen = {}

-- The look of a session: `context` the job's (its `discipline` and
-- `season`), `immersion` the player's choice, 'driver' or 'tv'. The era
-- and the period TV moments are read by the windows that differ by era.
function M.pick(context, immersion)
  local era = M.era(context and context.discipline, context and context.season)
  local recent = not era and (context and context.season or MODERN_TV) >= MODERN_TV
  local key = (era and era.id or recent and 'modern' or 'older') .. ':' .. tostring(immersion)
  if not chosen[key] then
    chosen[key] = setmetatable({
      era = era,
      colors = not era and CLEAR or nil,
      name = era and era.name or 'Modern',
      -- The period's TV moments, when the player chose them and the era has some.
      broadcast = immersion == 'tv' and BROADCAST[era and era.id or recent and 'modern'] or nil,
    }, { __index = MODERN })
  end
  return chosen[key]
end

return M
