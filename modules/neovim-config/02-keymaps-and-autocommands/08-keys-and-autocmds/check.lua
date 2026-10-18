-- Checks one goal of the keys-and-autocmds project, named by GOAL.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")
local goals = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local goal = os.getenv("GOAL")

local err = nc.start_error()
if err then
  if goal == "starts" then
    nc.fail(hints.start_message(err))
  else
    nc.fail("Neovim stopped reading your config at start-up: fix that first (see the goal \"starts without errors\")")
  end
  return nc.done()
end

local run = {
  starts = function() return {} end,
  chapter1 = goals.chapter1,
  leader = goals.leader,
  save = goals.leader_saves,
  relnum = goals.leader_relnum,
  jk = goals.jk,
  trim = goals.trim,
}
if run[goal] then
  for _, msg in ipairs(run[goal](nc)) do
    nc.fail(msg)
  end
else
  nc.fail("unknown goal " .. tostring(goal))
end
nc.done()
