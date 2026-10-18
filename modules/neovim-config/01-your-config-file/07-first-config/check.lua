-- Checks one goal of the first-config project, named by GOAL.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")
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

-- The learner's config text, read only to word a message, never to pass a goal.
local function config_mentions(word)
  local path = os.getenv("WORK_DIR") .. "/config/nvim/init.lua"
  local ok, lines = pcall(vim.fn.readfile, path)
  return ok and table.concat(lines, "\n"):find(word, 1, true) ~= nil
end

if goal == "starts" then
  -- Nothing more: no start-up error is the goal.
elseif goal == "numbers" then
  if vim.o.number ~= true then
    nc.fail("line numbers are still off: turn on number")
  end
  if vim.o.relativenumber ~= true then
    nc.fail("relative numbers are still off: turn on relativenumber")
  end
elseif goal == "tabs" then
  -- How wide a tab character shows, then what one indent (>>) puts in.
  -- (Pressing Tab itself is avoided: Neovim's own Tab mapping writes an LSP log.)
  if vim.fn.strdisplaywidth("\t") ~= 4 then
    nc.fail("a tab isn't 4 columns wide yet: set tabstop to a number, without quotes")
  end
  nc.scratch({ "x" })
  pcall(nc.press, "0>>")
  local line = vim.api.nvim_get_current_line()
  if line:find("\t", 1, true) then
    nc.fail("an indent still puts in a tab character: turn on expandtab, so indents are made of spaces")
  elseif line ~= "    x" then
    nc.fail("an indent (>>) isn't 4 columns wide yet: set shiftwidth to a number, without quotes")
  end
elseif goal == "signs" then
  if vim.o.signcolumn ~= "yes" then
    if config_mentions("signcolumn") then
      nc.fail("signcolumn is still " .. vim.o.signcolumn .. ": text needs quotes")
    else
      nc.fail("the sign column isn't always shown yet: set signcolumn")
    end
  end
else
  nc.fail("unknown goal " .. tostring(goal))
end
nc.done()
