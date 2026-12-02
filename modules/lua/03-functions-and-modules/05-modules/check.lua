-- Checks the modules lesson: main.lua requires the ready-made show.lua and
-- prints show.line("tabstop", 4).
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local lines, code, out = L.run("main.lua")
if code ~= 0 then
  local msg = L.error_line(out)
  if msg:find("show.lua' not found", 1, true) then
    msg = msg .. " (no .lua in the name you give require)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if #lines == 0 then
  return L.fail("main.lua doesn't print anything yet")
end
if not L.same_lines(lines, { "tabstop = 4" }) then
  return L.fail("main.lua doesn't print tabstop = 4 yet")
end
-- Beside a show.lua whose line uses := instead of =, main.lua must print
-- the changed line: proof that the text comes from show.line.
local _, dir = L.copy(L.read("main.lua") or "", {}, "main.lua")
vim.fn.writefile({
  "local M = {}",
  "function M.line(name, value)",
  '  return name .. " := " .. tostring(value)',
  "end",
  "return M",
}, dir .. "/show.lua")
local again = L.run(dir .. "/main.lua", dir)
if not L.same_lines(again, { "tabstop := 4" }) then
  L.fail("main.lua should print what show.line returns: load show with require and call show.line")
end
