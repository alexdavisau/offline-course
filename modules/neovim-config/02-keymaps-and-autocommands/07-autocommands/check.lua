-- Checks the autocommands lesson: trim_spaces runs before every write, so the
-- file on disk loses its trailing spaces (F15).
local G = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local nc, cfg = G.nc, G.cfg

if cfg.stopped(nc) then
  return nc.done()
end
G.trim()
nc.done()
