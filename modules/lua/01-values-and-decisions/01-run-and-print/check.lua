-- Checks the run-and-print lesson: main.lua prints "Neovim speaks Lua".
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local lines, code, text = L.run("main.lua")
if code ~= 0 then
  L.fail("main.lua stopped with an error: " .. L.error_line(text))
elseif #lines == 0 then
  L.fail("main.lua doesn't print anything yet: add a print(...) line below the comment")
elseif not L.has_line(lines, "Neovim speaks Lua") then
  L.fail("main.lua doesn't print the line yet: check the words, the capitals and the spaces")
end
