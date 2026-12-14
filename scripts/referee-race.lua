-- A simulated race for the Pit Box app (src-tauri/resources/csp/pitbox_referee):
-- the app's script runs a whole race in the toy race of referee-toy.lua, once
-- per profile of the built-in rulesets, and the timeline of what it did is
-- written as one HTML page that replays it: the messages the player sees,
-- when, and whether one comes before the last one left the screen; what each
-- of the app's windows draws, recorded from the script itself; the journal;
-- what the app asked of the game.
--
-- The player follows a script meant to trip each rule once (`PLAYER` below).
--
-- Run by `npm run referee:race` (scripts/referee-race.mjs):
--   luajit scripts/referee-race.lua <pitbox_referee.lua> <profiles dir> <out.html> <profile id>...

local SCRIPT, DIR, OUT = arg[1], arg[2], arg[3]
local IDS = { select(4, ...) }
local HERE = arg[0]:match('^(.*[/\\])') or ''
local stand_in = dofile(HERE .. 'referee-game.lua')
local toy = dofile(HERE .. 'referee-toy.lua')

-- The app's windows, as its manifest declares them: the page draws each at
-- its size, with what its function really draws (`drawn` below); those the
-- app opens itself (DISC§6.5) where and when it opens them.
local WINDOWS = stand_in.manifestWindows(SCRIPT)

-- The player's script, each step tripping one rule when its profile has it.
local PLAYER = {
  -- A standing start: a metre forward before the lights.
  creep_m = 1,
  -- Four wheels off at mid-lap on these racing laps.
  offs = { [2] = true, [3] = true, [4] = true, [5] = true },
  -- A touch with the car ahead on this racing lap.
  contact_lap = 3,
  -- The pit lane taken this fast on the player's own stop.
  lane_kmh = 95,
}

-- The scripted player, as the toy's driver (referee-toy.lua).
local script_driver = {
  creep = function(race)
    local k = race.m[0]
    if not race.s.rolling_start and race.w.sim.currentSessionTime > 1500 and not k.crept then
      k.crept = true
      return PLAYER.creep_m
    end
    return 0
  end,
  -- The player keeps the pace while the AI are held, behind the car ahead,
  -- as the app asks; and takes the green early at a rolling start.
  speed = function(race, v)
    if not race.anyHeld() then return v end
    -- Leading the queue, nobody to close on: the pace itself.
    local _, gap = race.ahead(0, true)
    v = (90 + (gap < math.huge and math.max(-30, math.min(40, (gap - 15) * 0.5)) or 0)) / 3.6
    local leader = race.w.cars[race.grid[1]]
    if race.s.rolling_start and leader.lapCount == 0 and leader.splinePosition > 0.985 then v = 150 / 3.6 end
    return v
  end,
  lane = function(race)
    return race.m[0].speeding and PLAYER.lane_kmh or toy.LANE_KMH
  end,
  -- Owing a penalty, or its own stop due.
  pits = function(race)
    return race.dtPending > 0 or race.stopDue()
  end,
  -- The offs at mid-lap, the touch with the car ahead.
  incidents = function(race)
    local w, k = race.w, race.m[0]
    local c = w.cars[0]
    local racing = c.lapCount - (race.s.rolling_start and 1 or 0)
    if PLAYER.offs[racing] and c.splinePosition > 0.5 and c.splinePosition < 0.505 then
      c.wheelsOutside = 4
    end
    if racing == PLAYER.contact_lap and not k.touched and c.splinePosition > 0.3 then
      local j = race.ahead(0)
      k.touched = true
      c.collidedWith, c.collisionDepth = j + 1, 0.05
      w.cars[j].collidedWith, w.cars[j].collisionDepth = 1, 0.05
    end
  end,
}

local function run(profile)
  local race = toy.race(SCRIPT, stand_in, profile, script_driver)
  local w, job = race.w, race.job
  -- What each window draws, out of the test mode and in it: its items each
  -- time they change. Any `ui` call the page cannot draw yet is kept by
  -- name, so a window never looks emptier than it is.
  local shots = {}
  for k in ipairs(WINDOWS) do shots[k] = { release = {}, test = {}, last = {} } end
  local function drawn(fn, test)
    job.test = test or nil
    local items = stand_in.draw(fn)
    job.test = nil
    return items
  end
  -- Every half second of the race: drawing every window each frame of a
  -- whole race, twice, made the page minutes long to build. A window the
  -- app opened is drawn only while open, and once: the test mode changes
  -- nothing in it.
  local SNAPSHOT_EVERY = 5
  local function snapshot()
    if race.frames % SNAPSHOT_EVERY ~= 1 then return end
    for k, win in ipairs(WINDOWS) do
      local place = w.windows[win.id]
      local own = nil
      for mode, test in pairs({ release = false, test = true }) do
        local items
        if place then
          own = own or (place.open and drawn(win.fn, false) or {})
          items = own
        else
          items = drawn(win.fn, test)
        end
        local key = {}
        for j, item in ipairs(items) do key[j] = table.concat(item, ':') end
        if place then
          key[#key + 1] = string.format('%s %d %d %d %d', tostring(place.open), place.x, place.y, place.w, place.h)
        end
        key = table.concat(key, '\n')
        if key ~= shots[k].last[mode] then
          shots[k].last[mode] = key
          local list = shots[k][mode]
          list[#list + 1] = {
            t = w.sim.currentSessionTime,
            items = items,
            open = place and place.open,
            x = place and place.x, y = place and place.y, w = place and place.w, h = place and place.h,
          }
        end
      end
    end
  end

  while not race.finished and race.frames < race.limit do
    race.step()
    snapshot()
  end
  local journal = race.close()
  local windows = {}
  for k, win in ipairs(WINDOWS) do
    windows[k] = {
      name = win.title, w = win.w, h = win.h, release = shots[k].release, test = shots[k].test,
      own = w.windows[win.id] ~= nil,
    }
  end
  return { rows = race.timeline, journal = journal, laps = race.lapsAt, windows = windows, duration = w.sim.currentSessionTime }
end

local data, failed = {}, 0
for _, id in ipairs(IDS) do
  local p = dofile(DIR .. '/' .. id .. '.lua')
  local ok, race = pcall(run, p)
  if not ok then
    failed = failed + 1
    print(('referee race %s: %s'):format(p.id, race))
    race = { failure = tostring(race) }
  end
  for _, row in ipairs(race.rows or {}) do
    local names = {}
    for k, car in ipairs(row.cars) do names[k] = car == 0 and 'player' or tostring(car) end
    row.who = row.cars[1] == 0 and #row.cars == 1 and 'player' or ('AI ' .. table.concat(names, ', '))
    row.cars = nil
  end
  race.id, race.rulesets, race.rules = p.id, p.rulesets, p.rules
  data[#data + 1] = race
end

-- The page: a profile chosen, its race replayed on a mock of the game's
-- screen — the banner, the race's state, the app's window in test mode —
-- and its timeline below. The look of CSP's banner is approached, not copied.
-- The page is a file of its own (referee-race-page.html): `__DATA__` in it is
-- replaced by the races.
local page = assert(io.open(HERE .. 'referee-race-page.html', 'rb'))
local PAGE = page:read('*a')
page:close()

local at = PAGE:find('__DATA__', 1, true)
local f = assert(io.open(OUT, 'w'))
f:write(PAGE:sub(1, at - 1), toy.json(data), PAGE:sub(at + #'__DATA__'))
f:close()
print(('referee race: %d profiles, %d failed: %s'):format(#data, failed, OUT))
os.exit(failed == 0 and 0 or 1)
