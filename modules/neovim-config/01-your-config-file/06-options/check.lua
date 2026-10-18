-- Checks the options lesson: line numbers on, and tabs 4 columns wide.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stopped(nc) then
  return nc.done()
end
if vim.o.number ~= true then
  nc.fail("line numbers are still off: set number to true, without quotes")
end
-- The width a tab shows at, as tabstop sets it.
if vim.fn.strdisplaywidth("\t") ~= 4 then
  if cfg.init_code():find("tabstop", 1, true) then
    nc.fail("tabs aren't the width the task asks for: give tabstop the number, without quotes")
  else
    nc.fail("tabs are still 8 columns wide: set the tabstop option")
  end
end
nc.done()
