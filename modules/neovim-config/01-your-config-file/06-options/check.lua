-- Checks the options lesson: line numbers on, and tabs 4 columns wide.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
if vim.o.number ~= true then
  nc.fail("line numbers are still off: set number to true, without quotes")
end
if vim.fn.strdisplaywidth("\t") ~= 4 then
  nc.fail("tabs aren't the width the task asks for: give tabstop a number, without quotes")
end
nc.done()
