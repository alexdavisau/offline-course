-- Checks the local-variables lesson: main.lua prints width's first value,
-- then 2, after storing 2 in width between the prints.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local got, lines, code, text = L.probe(L.read("main.lua") or "",
  [[io.stdout:write("@@" .. vim.json.encode({ width = tostring(width) }) .. "\n")]])
if code ~= 0 then
  L.fail("main.lua stopped with an error: " .. L.error_line(text, "main.lua"))
  return
end
if lines[1] ~= "8" then
  L.fail("the first print should still show width's first value, 8: leave the first line as it is")
  return
end
if not got or got.width ~= "2" then
  L.fail("width doesn't hold 2 at the end yet: store 2 in it between the two prints")
  return
end
if #lines ~= 2 or lines[2] ~= "2" then
  L.fail("main.lua should print two lines, 8 then 2: store 2 in width between the two prints")
  return
end
-- The same file with another first value must print it, then 2.
local changed = L.set_local(L.read("main.lua"), "width", "5")
if not changed then
  L.fail("keep the line local width = 8 at the top of main.lua")
  return
end
local again = L.run((L.copy(changed)))
if not L.same_lines(again, { "5", "2" }) then
  return L.fail("print width itself in both prints, and don't type the numbers in")
end
-- And with 7 stored in the middle instead of 2, the second print shows 7.
local moved, n = changed:gsub("(\n[ \t]*width%s*=%s*)2", "%17", 1)
if n == 0 then
  moved, n = changed:gsub("(\n[ \t]*local%s+width%s*=%s*)2", "%17", 1)
end
if n == 1 and not L.same_lines(L.run((L.copy(moved))), { "5", "7" }) then
  L.fail("print width itself in both prints, and don't type the numbers in")
end
