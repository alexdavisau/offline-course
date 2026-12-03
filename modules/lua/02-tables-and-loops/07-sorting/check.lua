-- Checks the sorting lesson: plugins sorted in place, then the first and
-- the last name printed.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ list = plugins }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  if text:find("=%s*table%.sort") then
    msg = msg .. " (table.sort gives back nothing: write it on a line of its own)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if not got or not vim.deep_equal(got.list, { "clock", "greet", "notes", "tree" }) then
  return L.fail("plugins isn't in order yet: sort it with table.sort")
end
if not L.same_lines(lines, { "clock", "tree" }) then
  return L.fail("main.lua should print two lines: the first name in the sorted list, then the last")
end
local changed = L.set_local(text, "plugins", '{ "oil", "lsp", "git", "fzf", "ale" }')
if not changed then
  return L.fail("keep the line local plugins = { ... } at the top of main.lua")
end
local _, again = L.probe(changed, "")
if not L.same_lines(again, { "ale", "oil" }) then
  L.fail("read the first and the last names from the sorted list, don't type them in")
end
