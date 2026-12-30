-- The probes of the test mode's window (a development build of Pit Box): the
-- calls whose release failed in the game, for a trial to play again by hand
-- (docs/essais-championnats/csp-en-jeu.md). Each button makes the call as it
-- is, nothing else.

local M = {}

local sim = ac.getSim()
local parked, aiParked = false, false

function M.draw()
  ui.text('Probes (csp-en-jeu.md):')
  if ui.button(parked and 'setCarNoInput: on' or 'setCarNoInput: off') then
    parked = not parked
    physics.setCarNoInput(parked)
  end
  if ui.button('lockUserControlsFor(10)') then physics.lockUserControlsFor(10) end
  if ui.button('lockUserControlsFor(0)') then physics.lockUserControlsFor(0) end
  if sim.carsCount > 1 and ui.button(aiParked and 'setAINoInput(1): on' or 'setAINoInput(1): off') then
    aiParked = not aiParked
    physics.setAINoInput(1, aiParked)
  end
end

return M
