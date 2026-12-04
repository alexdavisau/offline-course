-- Checks the buffers lesson: the buffer ends up as three lines with the
-- second replaced, and the count and second line are printed.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ lines = vim.api.nvim_buf_get_lines(0, 0, -1, false) }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if not got then
  return L.fail("main.lua didn't run to the end")
end
local want = { "# settings", "tabstop = 4", "number = true" }
local buf = got.lines
if not vim.deep_equal(buf, want) then
  if #buf == 1 and buf[1] == "" then
    return L.fail("the buffer is still empty")
  end
  if vim.deep_equal(buf, { "# settings", "tabstop = 8", "number = true" }) then
    return L.fail("the second line is still tabstop = 8")
  end
  if #buf ~= 3 then
    return L.fail("the buffer has " .. #buf .. " lines, not 3: lines count from 0, and a range stops just before its end")
  end
  return L.fail("the buffer's lines aren't the three the task gives: lines count from 0, so the second line is line 1")
end
if not L.same_lines(lines, { "3", "tabstop = 4" }) then
  return L.fail("main.lua should print two lines: the line count, then the second line")
end
-- The printed lines must be read from the buffer, not typed in: run it
-- again with every line set changed on the way in (each 4 made a 6, and a
-- list = true line added after number = true), so the buffer ends with
-- four lines and prints 4 and tabstop = 6. A print(3) still prints 3.
-- Only judged when the buffer came out as expected.
local vary = [[
local set_lines = vim.api.nvim_buf_set_lines
vim.api.nvim_buf_set_lines = function(buf, first, stop, strict, list)
  local changed = {}
  for _, line in ipairs(list) do
    changed[#changed + 1] = (line:gsub("4", "6"))
    if line == "number = true" then
      changed[#changed + 1] = "list = true"
    end
  end
  return set_lines(buf, first, stop, strict, changed)
end
]]
local again, again_lines, again_code = L.probe(vary .. text, report)
if again_code == 0 and again
  and vim.deep_equal(again.lines, { "# settings", "tabstop = 6", "number = true", "list = true" })
  and not L.same_lines(again_lines, { "4", "tabstop = 6" }) then
  L.fail("main.lua should print the line count and the second line as the buffer has them, not values typed in")
end
