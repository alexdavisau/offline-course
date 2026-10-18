-- Checks the insert-mappings lesson: jk in Insert mode leaves Insert mode,
-- tested by its effect (F15b): ihellojkx leaves "hell".
local G = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local nc, cfg = G.nc, G.cfg

if cfg.stopped(nc) then
  return nc.done()
end
G.jk()
nc.done()
