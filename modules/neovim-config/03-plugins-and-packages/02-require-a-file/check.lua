-- Checks the require-a-file lesson: init.lua loads lua/settings.lua with
-- require, and the options it sets are set.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

local NUDGE = { { "module '", "give require the name alone: no lua/ in front and no .lua at the end" } }
if cfg.stopped(nc, NUDGE) then
  return nc.done()
end
if package.loaded.settings == nil then
  nc.fail("init.lua doesn't load lua/settings.lua with require yet")
elseif vim.o.number ~= true or vim.o.scrolloff ~= 5 or vim.o.ignorecase ~= true then
  nc.fail("lua/settings.lua is loaded, but its options aren't all set: has it changed? Press Reset to get it back")
end
nc.done()
