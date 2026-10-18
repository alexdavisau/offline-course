-- Checks the packadd lesson: greet, an opt plugin, is loaded with packadd
-- before its setup runs, so Neovim starts with no error.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

local NUDGE = { { "module '", "greet waits in opt/: load it with packadd above the line that calls setup" } }
if cfg.stopped(nc, NUDGE) then
  return nc.done()
end
if vim.g.loaded_greet ~= true then
  nc.fail("greet isn't loaded yet: add packadd for it in init.lua")
elseif not package.loaded.greet or not package.loaded.greet.did_setup then
  nc.fail("greet is loaded, but its setup line no longer runs: keep the setup line from the starting file")
end
nc.done()
