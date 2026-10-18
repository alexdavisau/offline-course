-- Checks the require-a-file lesson: init.lua loads lua/settings.lua.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

if package.loaded.settings == nil then
  nc.fail("lua/settings.lua isn't loaded yet: load it from init.lua with require")
elseif vim.o.cursorline ~= true or vim.o.scrolloff ~= 3 then
  nc.fail("settings.lua was loaded, but its options aren't set: keep the file as it came")
end
nc.done()
