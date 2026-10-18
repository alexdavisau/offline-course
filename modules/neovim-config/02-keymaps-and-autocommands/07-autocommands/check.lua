-- Checks the autocommands lesson: trim_spaces runs before every write, so a
-- file written with :write has no spaces at its line ends on disk.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
local on_disk, in_buf = cfg.trims(nc)
if not on_disk then
  if in_buf then
    nc.fail("the spaces are trimmed after the file is written, so the file on disk keeps them: pick the event that happens just before a write")
  else
    nc.fail("writing a file doesn't trim its spaces yet: make an autocommand that runs trim_spaces")
  end
end
nc.done()
