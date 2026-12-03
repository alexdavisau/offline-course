-- Checks the maps lesson: opts gains tabstop = 4 and wrap = false, and the
-- file prints the value under the key named in name, then opts.wrap.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({
  tabstop = opts.tabstop,
  wrap = type(opts.wrap) .. " " .. tostring(opts.wrap),
  number = type(opts.number) .. " " .. tostring(opts.number),
}) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if not got then
  return L.fail("keep the map in a local called opts")
end
if got.tabstop ~= 4 then
  L.fail("opts.tabstop isn't 4 yet")
end
if got.wrap == "string false" then
  L.fail('opts.wrap is the text "false": false goes without quotes')
elseif got.wrap ~= "boolean false" then
  L.fail("opts has no wrap set to false yet")
end
if got.number ~= "boolean true" then
  L.fail("opts.number should still be true")
end
if got.tabstop ~= 4 or got.wrap ~= "boolean false" or got.number ~= "boolean true" then
  return
end
if lines[1] == "nil" then
  return L.fail("the first line is nil: read through name with square brackets, and no quotes")
end
if not L.same_lines(lines, { "4", "false" }) then
  return L.fail("main.lua should print two lines: the value under the key named in name, then opts.wrap")
end
local changed = L.set_local(text, "name", '"number"')
if not changed then
  return L.fail('keep the line local name = "tabstop" at the top of main.lua')
end
local _, again = L.probe(changed, "")
if not L.same_lines(again, { "true", "false" }) then
  L.fail("read the first value through name, with square brackets, not by typing the key")
end
