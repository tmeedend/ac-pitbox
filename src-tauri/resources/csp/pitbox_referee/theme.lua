-- The look of the Pit Box windows in the game (docs/SPEC-disciplines.md
-- DISC§6.5): colours, fonts, text sizes, margins and the frame, in one table
-- every window reads — no window writes a colour or a size of its own. The
-- table is chosen from the season's discipline and year, as the windows
-- themselves are chosen from its rules, and can change between two frames.

local M = {}

local function hex(h, a)
  return rgbm(tonumber(h:sub(1, 2), 16) / 255, tonumber(h:sub(3, 4), 16) / 255, tonumber(h:sub(5, 6), 16) / 255, a or 1)
end

-- The default look: Pit Box's own colours (src/lib/styles/global.css), the
-- background a shade see-through so the track shows behind.
local MODERN = {
  colors = {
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
  },
  fonts = {
    sans = ui.DWriteFont('Segoe UI'),
    bold = ui.DWriteFont('Segoe UI'):weight(ui.DWriteFont.Weight.Bold),
    mono = ui.DWriteFont('Consolas'),
  },
  -- Text sizes by what the text is, at scale 1.
  size = {
    badge = 9, -- a mark next to a figure: a move in the table, IND
    label = 10, -- a window's title, a field's name
    chip = 10,
    note = 11, -- a message's time, a gain
    meta = 12, -- an older message, a unit
    row = 13, -- a line of a table, a sentence
    message = 14, -- the last message, a status
    hint = 15, -- what to do now, in the pace window
    figure = 16,
    figureLg = 18,
    alert = 24,
    board = 28, -- the pit board's figures
    time = 30, -- a lap time, a place
    speed = 56,
  },
  -- The window's inner margins, left and right.
  gutter = { left = 14, right = 12 },
  -- The frame: the width of the red edge on the left of each window.
  frame = { accent = 3 },
}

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

local chosen = {}

-- The look of a session: `context` the job's (its `discipline` and
-- `season`), `immersion` the player's choice, 'driver' or 'tv'. The era
-- and the period TV moments are read by the windows that differ by era.
function M.pick(context, immersion)
  local era = M.era(context and context.discipline, context and context.season)
  local key = (era and era.id or 'modern') .. ':' .. tostring(immersion)
  if not chosen[key] then
    chosen[key] = setmetatable({
      era = era,
      name = era and era.name or 'Modern',
      tv = era ~= nil and immersion == 'tv',
    }, { __index = MODERN })
  end
  return chosen[key]
end

return M
