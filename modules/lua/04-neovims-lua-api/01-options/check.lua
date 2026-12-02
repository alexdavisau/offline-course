-- Checks the options lesson: tabstop 4, wildignore *.o,*.pyc,*.tmp, and
-- both printed.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ ts = vim.o.tabstop, wi = vim.o.wildignore }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  if msg:find("expected number, got string", 1, true) then
    msg = msg .. " (a number goes without quotes)"
  elseif text:find("%.append%s*%(") then
    msg = msg .. " (call append with : after the option)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if not got then
  return L.fail("main.lua didn't run to the end")
end
if got.ts ~= 4 then
  L.fail("tabstop isn't 4 yet")
end
if got.wi ~= "*.o,*.pyc,*.tmp" then
  if got.wi == "*.o,*.pyc" then
    L.fail("wildignore doesn't have *.tmp added yet")
  else
    L.fail("wildignore doesn't hold *.o, *.pyc and *.tmp, in that order, yet")
  end
end
if got.ts == 4 and got.wi == "*.o,*.pyc,*.tmp" and not L.same_lines(lines, { "4", "*.o,*.pyc,*.tmp" }) then
  L.fail("main.lua should print two lines: vim.o.tabstop, then vim.o.wildignore")
end
