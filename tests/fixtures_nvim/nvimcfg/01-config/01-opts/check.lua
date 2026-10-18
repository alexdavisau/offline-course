-- Checks the options lesson: line numbers on, and tabs 4 columns wide.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")

local err = nc.start_error()
if err then
  local file, line, what = err:match("^(.-):(%d+): (.*)$")
  nc.fail("Neovim stopped reading " .. file .. " at line " .. line .. ": " .. what)
  return nc.done()
end
if vim.o.number ~= true then
  nc.fail("line numbers are still off: set number to true, without quotes")
end
if vim.o.tabstop ~= 4 then
  nc.fail("tabs aren't the width the task asks for: give tabstop a number, without quotes")
end
nc.done()
