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
if got.ts == 4 and got.wrap == false and not L.same_lines(lines, { "4", "false" }) then
  L.fail("main.lua should print two lines: vim.o.tabstop, then vim.o.wrap")
end
