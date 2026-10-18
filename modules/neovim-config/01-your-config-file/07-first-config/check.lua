-- Checks one goal of the first-config project, named by $GOAL.
local G = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local nc, cfg = G.nc, G.cfg
local goal = os.getenv("GOAL")

if goal == "start" then
  cfg.stopped(nc)
  return nc.done()
end
if nc.start_error() then
  nc.fail("fix the start-up error first: see starts without errors")
  return nc.done()
end

if goal == "numbers" then
  G.numbers()
elseif goal == "tabs" then
  G.tabs()
elseif goal == "signs" then
  G.signs()
else
  nc.fail("unknown goal " .. tostring(goal))
end
nc.done()
