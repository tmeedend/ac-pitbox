-- The one-lap qualifying (docs/SPEC-disciplines.md DISC§13.2): the player
-- drives it alone. Every AI waits in its pit for the whole session; the
-- player drives out when they like, laps once to the line, then sets their
-- one flying lap. Its time, and whether it counts, go to the journal: Pit
-- Box takes the player's time from there, not from the game's best lap, and
-- draws the AI's. Running the AI one by one took minutes of waiting and
-- failed in five trials (docs/essais-championnats/csp-en-jeu.md); and the
-- game adds laps of its own when a session is left early, which a best lap
-- would count.

local windows = require('windows')

local M = {}
-- Long enough to outlast any session.
local FOREVER = 1e6
-- Seconds after the flying lap before its time is read: the game has
-- recorded it by then.
local SETTLE = 1

local sim = ac.getSim()
local session = -1
-- The session's clock at the last frame: running back means the session was
-- restarted from the game's menu, its index unchanged.
local lastTime = nil
-- The player's lap, in a one-lap session: { phase = 'out' | 'flying' |
-- 'ending' | 'done', laps, endAt, ms, valid, cut }.
local mine = nil

-- Set by the referee: notes a fact of car `i` in the journal, with `fields`.
M.note = function() end

local function now()
  return sim.currentSessionTime / 1000
end

local function hold()
  for i = 1, sim.carsCount - 1 do physics.setAITimeToStart(i, FOREVER) end
end

-- A lap ends when the game counts one more: the first ends the lap out of
-- the pits, the second the flying lap — in the pit lane too, where the line
-- crosses it on most tracks and a player ends their lap coming in.
local function follow(car)
  local crossed = mine.laps ~= nil and car.lapCount > mine.laps
  mine.laps = car.lapCount
  if mine.phase == 'out' and crossed then
    mine.phase = 'flying'
    windows.tell('Your flying lap: no second chance')
  elseif mine.phase == 'flying' and crossed then
    mine.phase, mine.endAt = 'ending', now()
  elseif mine.phase == 'ending' and now() - mine.endAt >= SETTLE then
    local ms = car.previousLapTimeMs or 0
    mine.phase, mine.ms, mine.valid = 'done', ms, ms > 0 and car.isLastLapValid ~= false
    M.note(0, 'one_lap', { ms = ms, valid = mine.valid })
    windows.tell(mine.valid
      and string.format('Your lap: %s. The others\' times come with the results: you can leave', windows.lapTime(ms))
      -- No time: the back of the grid, whatever the others do.
      or string.format('Qualifying over: no time, P%d. You can leave the session', sim.carsCount))
  end
end

-- Each frame: `kind`, the session's kind in the job; `brief`, its running
-- order and fuel (DISC§9.5), nil where the season says nothing of them.
function M.update(kind, brief)
  if sim.currentSessionIndex ~= session then
    session, mine = sim.currentSessionIndex, nil
    lastTime = nil
    if kind == 'one_lap_qualifying' then
      mine = { phase = 'out' }
      hold()
      windows.tell('One-lap qualifying: you run alone, one lap out, then one flying lap, no second chance')
      if brief and brief.place then
        windows.tell(string.format('Running order: you go out %d of %d', brief.place[1], brief.place[2]))
      end
      if brief and brief.race_fuel then windows.tell('This lap is run on race fuel') end
    end
  end
  if not mine then return end
  -- Restarted: the AI held again, the laps counted afresh; a lap done stays
  -- done, with no second chance. A clock below zero is the game between
  -- sessions, no restart.
  local t = sim.currentSessionTime
  if t >= 0 then
    if lastTime and t < lastTime then
      hold()
      mine.laps = nil
      if mine.phase ~= 'done' then mine.phase = 'out' end
    end
    lastTime = t
  end
  if mine.phase == 'done' then return end
  local car = ac.getCar(0)
  if car then follow(car) end
end

-- The referee saw the player cut (DISC§6.5): whether it costs the one lap,
-- that is, the flying lap is under way; the lap is then shown lost at once.
function M.cut()
  if not (mine and mine.phase == 'flying') then return false end
  mine.cut = true
  return true
end

-- The player's lap as the qualifying window shows it: nil outside a one-lap
-- session.
function M.status()
  return mine and { phase = mine.phase, ms = mine.ms, valid = mine.valid, cut = mine.cut }
end

return M
