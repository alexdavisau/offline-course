-- Checks the numbers lesson: main.lua prints the whole tab stops in columns,
-- then the columns left over, worked out from both variables.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local lines, code, text = L.run("main.lua")
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(text))
end
if #lines ~= 2 then
  return L.fail("main.lua should print two numbers, one per line")
end
if not (lines[1]:match("^%d+%.?%d*$") and lines[2]:match("^%d+%.?%d*$")) then
  return L.fail("print just the number on each line, with no words around it")
end
if lines[1] == "19.5" then
  L.fail("the first number has a fraction: round it down to a whole number")
elseif lines[1] ~= "19" then
  L.fail("the first number isn't how many whole tab stops fit: divide columns by tabstop")
end
if lines[2] ~= "2" then
  L.fail("the second number isn't the columns left over: that's the remainder after dividing")
end
if lines[1] ~= "19" or lines[2] ~= "2" then
  return
end
local changed = L.set_local(L.read("main.lua"), "columns", "93")
changed = changed and L.set_local(changed, "tabstop", "8")
if not changed then
  return L.fail("keep the lines local columns = 78 and local tabstop = 4 at the top of main.lua")
end
local again = L.run((L.copy(changed)))
if not L.same_lines(again, { "11", "5" }) then
  L.fail("work both numbers out from columns and tabstop, don't type them in")
end
