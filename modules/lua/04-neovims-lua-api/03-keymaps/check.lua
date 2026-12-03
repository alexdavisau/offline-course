-- Checks the keymaps lesson: with Space as the leader, <leader>n in Normal
-- mode switches number on, then off. Tested by pressing the keys.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[
local function key(k)
  vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes(k, true, false, true), "x", false)
end
vim.o.number = false
key(" n")
local one = vim.o.number
key(" n")
local two = vim.o.number
io.stdout:write("@@" .. vim.json.encode({
  one = one, two = two, leader = tostring(vim.g.mapleader),
  backslash = vim.fn.maparg("\\n", "n") ~= "",
  space_text = vim.fn.maparg("<Space>n", "n") ~= "",
}) .. "\n")]]
local got, _, code, out = L.probe(text, report)
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if not got then
  return L.fail("main.lua didn't run to the end")
end
if got.leader == "<Space>" then
  return L.fail('the leader is the text <Space>, not a space: write it as " "')
end
if got.leader ~= " " then
  return L.fail("the leader isn't Space yet: store a string holding one space in vim.g.mapleader")
end
-- The leader is checked first, so mapping " n" directly doesn't pass.
if got.one and not got.two then
  return
end
if got.backslash then
  return L.fail("the mapping was made before the leader was set, so it uses a backslash: move the leader line above it")
end
if got.one and got.two then
  return L.fail("Space then n turns number on, but pressing it again doesn't turn it off: the action must switch number to the opposite of what it is, each time")
end
L.fail("Space then n doesn't turn number on yet: map <leader>n in Normal mode")
