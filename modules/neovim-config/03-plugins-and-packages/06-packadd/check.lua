-- Checks the packadd lesson: greet, from opt/, is loaded before its setup.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

if vim.g.loaded_greet ~= true then
  nc.fail("greet isn't loaded at start yet: load it with packadd in init.lua")
elseif not require("greet").did_setup then
  nc.fail("greet is loaded, but its setup didn't run: keep the setup line from the starter")
end
nc.done()
