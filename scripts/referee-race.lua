-- Every profile of the built-in rulesets raced once by the Pit Box app
-- (src-tauri/resources/csp/pitbox_referee) in the toy race of
-- referee-toy.lua, the scripted player tripping each rule once: a check that
-- the app's script runs a whole race of each without failing. The race is
-- watched, and driven, on the live bench (referee-live.mjs).
--
-- Run by `npm run referee:race` (scripts/referee-race.mjs):
--   luajit scripts/referee-race.lua <pitbox_referee.lua> <profiles dir> <profile id>...

local SCRIPT, DIR = arg[1], arg[2]
local IDS = { select(3, ...) }
local HERE = arg[0]:match('^(.*[/\\])') or ''
local stand_in = dofile(HERE .. 'referee-game.lua')
local toy = dofile(HERE .. 'referee-toy.lua')

local function run(profile)
  local race = toy.race(SCRIPT, stand_in, profile, toy.scripted)
  while not race.finished and race.frames < race.limit do
    race.step()
  end
  race.close()
  if not race.finished then error('time out: the race did not finish') end
end

local failed = 0
for _, id in ipairs(IDS) do
  local p = dofile(DIR .. '/' .. id .. '.lua')
  local ok, err = pcall(run, p)
  if not ok then
    failed = failed + 1
    print(('referee race %s: %s'):format(p.id, err))
  end
end
print(('referee race: %d profiles, %d failed'):format(#IDS, failed))
os.exit(failed == 0 and 0 or 1)
