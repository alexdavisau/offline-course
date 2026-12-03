-- Checks the ipairs lesson: one "plugin i of n: name" line per plugin.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local _, lines, code, out = L.probe(text, "")
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
local want = { "plugin 1 of 3: greet", "plugin 2 of 3: clock", "plugin 3 of 3: notes" }
if #lines == 0 then
  return L.fail("main.lua doesn't print anything yet: loop over plugins with ipairs")
end
if #lines ~= 3 then
  return L.fail("main.lua should print one line per plugin, three in all")
end
if not L.same_lines(lines, want) then
  return L.fail("the lines aren't in the form plugin 1 of 3: greet yet: check the words, the spaces and the order")
end
local changed = L.set_local(text, "plugins", '{ "tree", "git" }')
if not changed then
  return L.fail("keep the line local plugins = { ... } at the top of main.lua")
end
local _, again = L.probe(changed, "")
if not L.same_lines(again, { "plugin 1 of 2: tree", "plugin 2 of 2: git" }) then
  L.fail("work the lines out from the list with a loop and #, don't type them in")
end
