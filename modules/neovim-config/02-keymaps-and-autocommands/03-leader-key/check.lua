-- Checks the leader-key lesson: Space is the leader, and Space then n
-- switches relative numbers.
local G = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local nc, cfg = G.nc, G.cfg

if cfg.stopped(nc) then
  return nc.done()
end
if G.leader() then
  G.leader_toggles("the leader")
end
nc.done()
