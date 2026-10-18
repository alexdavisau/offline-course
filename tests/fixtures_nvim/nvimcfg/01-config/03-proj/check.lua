-- Checks one goal of the project, named by GOAL.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local goal = os.getenv("GOAL")

local err = nc.start_error()
if err then
  local file, line, what = err:match("^(.-):(%d+): (.*)$")
  nc.fail("Neovim stopped reading " .. file .. " at line " .. line .. ": " .. what)
  return nc.done()
end
if goal == "numbers" then
  nc.scratch({ "one", "two" })
  if not vim.wo.number then
    nc.fail("a file opens without line numbers: set number to true")
  end
elseif goal == "greet" then
  nc.press("<Space>g")
  if vim.g.greet_last == nil then
    nc.fail("Space then g didn't greet: set mapleader before your mappings, and map <leader>g to greet's hello")
  elseif not require("greet").did_setup then
    nc.fail("greet said hello, but it isn't set up yet: call its setup")
  end
else
  nc.fail("this check doesn't know the goal " .. tostring(goal))
end
nc.done()
