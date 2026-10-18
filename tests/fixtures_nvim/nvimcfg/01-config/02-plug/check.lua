-- Checks the packadd lesson: greet loaded from opt, then set up.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")

local err = nc.start_error()
if err then
  local file, line, what = err:match("^(.-):(%d+): (.*)$")
  nc.fail("Neovim stopped reading " .. file .. " at line " .. line .. ": " .. what)
  return nc.done()
end
if not vim.g.loaded_greet then
  nc.fail("greet isn't loaded: load it with packadd before you set it up")
end
local ok, greet = pcall(require, "greet")
if not (ok and greet.did_setup) then
  nc.fail("greet isn't set up yet: call its setup after packadd")
end
nc.done()
