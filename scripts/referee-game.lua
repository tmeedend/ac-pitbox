-- A stand-in for the parts of the CSP API the Pit Box app calls
-- (src-tauri/resources/csp/pitbox_referee), shared by its bench
-- (referee-bench.lua) and its simulated race (referee-race.lua).
--
-- `game(path, job, opts)` builds a game — its sessions, its cars, what the
-- script asked of it — and runs the app's script at `path` in it.

local SessionType = { Practice = 1, Qualify = 2, Race = 3 }

-- A stand-in game: its session, its cars, and what the script asked of it.
-- `cars` are 0-based by index, as the game's.
local function game(path, job, opts)
  local w = {
    sessions = opts.sessions,
    cars = {},
    calls = {},
    messages = {},
    journal = nil,
    sim = {
      carsCount = #opts.cars,
      currentSessionIndex = opts.session or 0,
      currentSessionTime = 0,
      raceSessionType = SessionType.Practice,
      isSessionStarted = false,
      isReplayActive = false,
      rainWetness = 0,
      trackLengthM = opts.trackLengthM or 5000,
      speedLimitKmh = 80,
    },
  }
  for i, c in ipairs(opts.cars) do
    w.cars[i - 1] = {
      index = i - 1,
      isConnected = true,
      fuel = c.fuel or 50,
      aiLevel = c.aiLevel or 0.9,
      name = c.name or ('Car ' .. (i - 1)),
      compoundIndex = 0,
      splinePosition = 0,
      wheelsOutside = 0,
      lapCutsCount = 0,
      physicsAvailable = true,
      collidedWith = -1,
      collisionDepth = 0,
      isInPit = false,
      isInPitlane = false,
      lapCount = 0,
      drsActive = false,
      racePosition = i,
      speedKmh = 0,
      previousLapTimeMs = 0,
      isRaceFinished = false,
      wheels = { [0] = { tyreVirtualKM = 10 }, { tyreVirtualKM = 10 }, { tyreVirtualKM = 10 }, { tyreVirtualKM = 10 } },
    }
  end
  local function session()
    return w.sessions[w.sim.currentSessionIndex + 1]
  end
  w.sim.raceSessionType = session().type

  local function record(name, ...)
    w.calls[#w.calls + 1] = { name = name, args = { ... } }
  end
  physics = setmetatable({
    allowed = function() return opts.physics ~= false end,
    -- The game's effect, for the frames after.
    setCarFuel = function(i, litres)
      record('setCarFuel', i, litres)
      w.cars[i].fuel = litres
    end,
  }, { __index = function(_, name) return function(...) record(name, ...) end end })
  ac = {
    FolderID = { ACDocuments = 1 },
    SessionType = SessionType,
    PenaltyType = { MandatoryPits = 1 },
    getFolder = function() return 'documents' end,
    getSim = function() return w.sim end,
    getCar = function(i) return w.cars[i] end,
    getSession = function(i) return w.sessions[i + 1] end,
    getDriverName = function(i) return w.cars[i].name end,
    getPatchVersionCode = function() return 3000 end,
    setMessage = function(_, text) w.messages[#w.messages + 1] = text end,
    warn = function(text) error('the app warned: ' .. text) end,
    onRelease = function() end,
    ControlButton = function() return { pressed = function() return false end } end,
  }
  ui = { KeyIndex = { H = 72 }, text = function() end }
  -- The job is handed over as it is: the bench reads no JSON.
  JSON = {
    parse = function() return job end,
    stringify = function(t) return t end,
  }
  io.load = function() return 'job' end
  io.save = function(_, data)
    w.journal = data
    return true
  end
  script = {}
  dofile(path)

  -- One frame of the game, after `change` set what moved in it.
  function w.frame(change)
    if change then change(w) end
    script.update(0.016)
    w.sim.currentSessionTime = w.sim.currentSessionTime + 16
  end
  -- The race started: one frame on the grid, one off it.
  function w.start()
    w.frame()
    w.frame(function() w.sim.isSessionStarted = true end)
  end
  -- A stop of car `i` that takes it from `from` to `to` litres.
  function w.stop(i, from, to)
    local car = w.cars[i]
    w.frame(function() car.isInPitlane = true end)
    w.frame(function() car.isInPit, car.fuel = true, from end)
    w.frame(function() car.fuel = to end)
    w.frame(function() car.isInPit = false end)
    w.frame(function() car.isInPitlane = false end)
  end
  -- A stop of car `i` at lap `lap` that changes its first `tyres` tyres.
  function w.tyreStop(i, lap, tyres)
    local car = w.cars[i]
    car.lapCount = lap
    w.frame(function() car.isInPitlane = true end)
    w.frame(function() car.isInPit = true end)
    w.frame(function()
      for k = 0, tyres - 1 do car.wheels[k].tyreVirtualKM = 0 end
    end)
    w.frame(function() car.isInPit = false end)
    w.frame(function() car.isInPitlane = false end)
  end
  function w.calledWith(name, i)
    local found = {}
    for _, c in ipairs(w.calls) do
      if c.name == name and c.args[1] == i then found[#found + 1] = c.args[2] end
    end
    return found
  end
  function w.said(pattern)
    for _, m in ipairs(w.messages) do
      if m:find(pattern) then return true end
    end
    return false
  end
  function w.events(kind, i)
    local found = {}
    for _, e in ipairs(w.journal and w.journal.events or {}) do
      if e.kind == kind and e.car == i then found[#found + 1] = e end
    end
    return found
  end
  return w
end

return { game = game, SessionType = SessionType }
