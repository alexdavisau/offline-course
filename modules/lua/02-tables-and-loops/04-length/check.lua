-- Checks the length lesson: "sql" added to the end with #, then the count
-- printed; a longer list must give a longer count.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ n = #filetypes, last = filetypes[#filetypes] }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if not got or got.n ~= 3 or got.last ~= "sql" then
  return L.fail('filetypes doesn\'t end with "sql" yet, after the two file types it starts with')
end
if not L.same_lines(lines, { "3" }) then
  return L.fail("main.lua should print one line: how many file types there are")
end
local changed = L.set_local(text, "filetypes", '{ "c", "go", "rust", "toml" }')
if not changed then
  return L.fail("keep the line local filetypes = { ... } at the top of main.lua")
end
local again, lines2 = L.probe(changed, report)
if not again or again.n ~= 5 or again.last ~= "sql" then
  return L.fail("add the item at the next free position, worked out with #, not at a typed-in number")
end
if not L.same_lines(lines2, { "5" }) then
  L.fail("print the count with #filetypes, don't type it in")
end
