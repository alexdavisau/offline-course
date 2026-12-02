-- Checks the pcall lesson: each value through pcall, "value: ok" or
-- "value: <message>", for the starter list and another.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local _, lines, code, out = L.probe(text, "")
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  if msg:find("tabstop must be", 1, true) then
    msg = msg .. " (check_tabstop's error wasn't caught: pass the function and the value to pcall separately)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if #lines == 0 then
  return L.fail("main.lua doesn't print anything yet")
end
local want = { "4: ok", "0: tabstop must be from 1 to 16", "eight: tabstop must be a number" }
if not L.same_lines(lines, want) then
  if L.has_line(lines, "4: true") or L.has_line(lines, "4: 4") then
    return L.fail("a value that works should print ok, not what pcall gave back")
  end
  return L.fail("main.lua should print one line per value, value: ok or value: and the message: check the words and spaces")
end
local changed = L.set_local(text, "values", "{ 8, 99, 16 }")
if not changed then
  return L.fail("keep the line local values = { ... } in main.lua")
end
local _, again = L.probe(changed, "")
if not L.same_lines(again, { "8: ok", "99: tabstop must be from 1 to 16", "16: ok" }) then
  L.fail("work each line out from the list and pcall's answer, don't type them in")
end
