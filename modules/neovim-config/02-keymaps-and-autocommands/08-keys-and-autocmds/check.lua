-- Checks one goal of the keys-and-autocmds project, named by $GOAL.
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

local LEADER_GOAL = "Space is the leader"
if goal == "settings" then
  -- relativenumber is on in the settings; <leader>n only switches it later.
  G.numbers()
  G.tabs()
  G.signs()
elseif goal == "leader" then
  G.leader()
elseif goal == "save" then
  G.leader_saves("w", LEADER_GOAL)
elseif goal == "toggle" then
  G.leader_toggles(LEADER_GOAL)
elseif goal == "jk" then
  G.jk()
elseif goal == "trim" then
  G.trim()
else
  nc.fail("unknown goal " .. tostring(goal))
end
nc.done()
