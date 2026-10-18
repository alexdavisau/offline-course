-- Checks the packadd lesson: greet, an opt plugin, is loaded with packadd
-- before its setup line runs.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
local greet = package.loaded.greet
if vim.g.loaded_greet ~= true then
  nc.fail("greet isn't loaded yet: packadd it in init.lua")
elseif not (greet and greet.did_setup) then
  nc.fail("greet is loaded, but not set up: keep the starter's setup line below your packadd")
end
nc.done()
