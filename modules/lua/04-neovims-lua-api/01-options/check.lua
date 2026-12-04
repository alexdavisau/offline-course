-- Checks the options lesson: tabstop 4 and wrap off, both printed.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ ts = vim.o.tabstop, wrap = vim.o.wrap }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  -- Read the learner's file for the wording only: a quoted value given to
  -- an option (Neovim versions word the error differently).
  if text:find("vim%.o%.%w+%s*=%s*[\"']") or text:find("vim%.o%.%w+%s*=%s*%[%[") then
    msg = msg .. " (a number, true or false goes without quotes)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if not got then
  return L.fail("main.lua didn't run to the end")
end
if got.ts ~= 4 then
  L.fail("tabstop isn't 4 yet")
end
if got.wrap ~= false then
  L.fail("wrap is still on")
end
if got.ts ~= 4 or got.wrap ~= false then
  return
end
if not L.same_lines(lines, { "4", "false" }) then
  return L.fail("main.lua should print two lines: vim.o.tabstop, then vim.o.wrap")
end
-- The printed lines must be read from the options, not typed in: run it
-- again with every setting shifted (tabstop 2 more, wrap the other way),
-- so vim.o.tabstop and vim.o.wrap print 6 and true. A print(4) still
-- prints 4. Only judged when the shift took (a setting made some other
-- way, such as vim.cmd, isn't shifted).
local shift = [[
local set_option = vim.api.nvim_set_option_value
vim.api.nvim_set_option_value = function(name, value, opts)
  if name == "tabstop" and type(value) == "number" then
    value = value + 2
  elseif name == "wrap" and type(value) == "boolean" then
    value = not value
  end
  return set_option(name, value, opts)
end
]]
local again, again_lines, again_code = L.probe(shift .. text, report)
if again_code == 0 and again and again.ts == 6 and again.wrap == true
  and not L.same_lines(again_lines, { "6", "true" }) then
  L.fail("main.lua should print vim.o.tabstop and vim.o.wrap themselves, not the values typed in")
end
