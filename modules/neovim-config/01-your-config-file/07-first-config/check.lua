-- Checks one goal of the first-config project, named by GOAL.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")
local goal = os.getenv("GOAL")

local err = nc.start_error()
if err then
  if goal == "start" then
    nc.fail(cfg.start_message(err))
  else
    nc.fail("fix the start-up error first: see starts without errors")
  end
  return nc.done()
end

if goal == "start" then
  -- Nothing more: no start-up error is the goal.
elseif goal == "numbers" then
  if vim.o.number ~= true then
    nc.fail("line numbers are still off: set number")
  end
  if vim.o.relativenumber ~= true then
    nc.fail("relative numbers are still off: set relativenumber")
  end
else
  local probs = cfg.settings_problems(nc)
  for _, p in ipairs(probs) do
    local about_signs = p:find("sign", 1, true) ~= nil
    local about_tabs = p:find("tab", 1, true) ~= nil or p:find("indent", 1, true) ~= nil
    if (goal == "signs" and about_signs) or (goal == "tabs" and about_tabs) then
      nc.fail(p)
    end
  end
  if goal ~= "signs" and goal ~= "tabs" then
    nc.fail("unknown goal: " .. tostring(goal))
  end
end
nc.done()
