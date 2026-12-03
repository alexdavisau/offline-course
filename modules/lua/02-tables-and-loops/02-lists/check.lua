-- Checks the lists lesson: print the second item, replace the third with
-- "sql", print the third; read from the list, not typed in.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = 'io.stdout:write("@@" .. vim.json.encode({ third = filetypes[3] }) .. "\\n")'
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if #lines == 0 then
  return L.fail("main.lua doesn't print anything yet")
end
if lines[1] ~= "python" then
  return L.fail("the first line printed isn't the second file type")
end
if not got or got.third ~= "sql" then
  return L.fail('the third item in filetypes isn\'t "sql" yet: store it into position 3')
end
if lines[2] ~= "sql" or #lines ~= 2 then
  return L.fail("main.lua should print two lines: the second file type, then the third once it's replaced")
end
local changed = L.set_local(text, "filetypes", '{ "c", "rust", "go" }')
if not changed then
  return L.fail("keep the line local filetypes = { ... } at the top of main.lua")
end
local _, again = L.probe(changed, "")
if not L.same_lines(again, { "rust", "sql" }) then
  L.fail("read the items from filetypes with [ ], don't type the words in")
end
