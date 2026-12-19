-- The drawing of the Pit Box windows and TV pieces in the game
-- (DISC§6.5): rectangles and texts at a scale (`P.K`), every size given at
-- scale 1, the texts in DirectWrite fonts. What is drawn with no font or no
-- colour takes the look's (`P.sans`, `P.figureFont`, `P.ink`, set by whoever
-- draws).

local P = {}
P.sans, P.figureFont, P.ink = nil, nil, rgbm(1, 1, 1, 1)

-- The scale of what is drawn: every size below is at scale 1.
P.K = 1
-- How opaque what is drawn is: below 1 while a window fades back in.
P.alpha = 1

local function faded(color)
  if P.alpha >= 1 or not color then return color end
  return rgbm(color.r, color.g, color.b, (color.mult or 1) * P.alpha)
end
P.faded = faded

function P.rect(x1, y1, x2, y2, color, round)
  ui.drawRectFilled(vec2(x1 * P.K, y1 * P.K), vec2(x2 * P.K, y2 * P.K), faded(color), (round or 0) * P.K)
end

function P.outline(x1, y1, x2, y2, color, round, thick)
  ui.drawRect(vec2(x1 * P.K, y1 * P.K), vec2(x2 * P.K, y2 * P.K), faded(color), (round or 0) * P.K, nil, (thick or 1) * P.K)
end

function P.text(s, size, x, y, color, font)
  ui.pushDWriteFont(font or P.sans)
  ui.dwriteDrawText(s, size * P.K, vec2(x * P.K, y * P.K), faded(color or P.ink))
  ui.popDWriteFont()
end

function P.width(s, size, font)
  ui.pushDWriteFont(font or P.sans)
  local v = ui.measureDWriteText(s, size * P.K)
  ui.popDWriteFont()
  return v.x / P.K
end

-- Right-aligned at `x`.
function P.textRight(s, size, x, y, color, font)
  P.text(s, size, x - P.width(s, size, font), y, color, font)
end

-- The width of one character, kept: the runs below measure them one by one.
local widths = {}
function P.charWidth(ch, size, font)
  local byFont = widths[font] or {}
  widths[font] = byFont
  local key = ch .. size * P.K
  if not byFont[key] then byFont[key] = P.width(ch, size, font) end
  return byFont[key]
end

-- A run drawn character by character: its letters spaced by `track` (a
-- share of the size), its digits in cells of one width, so that a figure
-- that changes does not shake (DirectWrite gives Barlow's digits widths of
-- their own, and CSP offers no tabular figures). Returns its width; draws
-- nothing without `color`.
function P.run(s, size, x, y, color, font, track)
  local cell = 0
  for d = 0, 9 do cell = math.max(cell, P.charWidth(tostring(d), size, font)) end
  local cx = x
  for ch in s:gmatch('[%z\1-\127\194-\244][\128-\191]*') do
    local w = P.charWidth(ch, size, font)
    if ch:match('%d') then
      if color then P.text(ch, size, cx + (cell - w) / 2, y, color, font) end
      w = cell
    elseif color then
      P.text(ch, size, cx, y, color, font)
    end
    cx = cx + w + size * (track or 0)
  end
  return cx - x
end

-- A figure: condensed bold, its digits of one width.
function P.figure(s, size, x, y, color, font)
  return P.run(s, size, x, y, color, font or P.figureFont)
end

function P.figureRight(s, size, x, y, color, font)
  local w = P.run(s, size, 0, 0, nil, font or P.figureFont)
  P.run(s, size, x - w, y, color, font or P.figureFont)
end

-- `s` on lines that keep to `maxW`, `most` of them at most, the last one
-- cut short when the rest does not fit: a long message ran out of the
-- window, and on one line it lost its end (seen in the game).
function P.wrap(s, size, maxW, font, most)
  local lines, line = {}, nil
  for word in s:gmatch('%S+') do
    local try = line and (line .. ' ' .. word) or word
    if line and P.width(try, size, font) > maxW then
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
  if P.width(last, size, font) > maxW then
    repeat last = last:sub(1, -2) until #last <= 1 or P.width(last .. '...', size, font) <= maxW
    lines[#lines] = last .. '...'
  end
  return lines
end

return P
