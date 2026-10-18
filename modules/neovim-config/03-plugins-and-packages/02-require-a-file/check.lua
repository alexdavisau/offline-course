-- Checks the require-a-file lesson: init.lua loads lua/settings.lua.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
if package.loaded.settings == nil then
  nc.fail("init.lua doesn't load lua/settings.lua yet: add a require line")
elseif vim.o.number ~= true or vim.o.cursorline ~= true or vim.o.wrap ~= false then
  nc.fail("settings was loaded, but its options aren't all set: keep lua/settings.lua as the starter has it")
end
nc.done()
