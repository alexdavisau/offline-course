-- Checks the vim-opt lesson: wildignore *.o,*.pyc,*.tmp, printed.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ wi = vim.o.wildignore }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  -- append called with . fails inside Neovim's own code, whose message
  -- means nothing to the learner: say what to change instead.
  if text:find("%.append%s*%(") then
    return L.fail("main.lua stopped with an error: append is called with . here; call it with : after the option")
  end
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if not got then
  return L.fail("main.lua didn't run to the end")
end
if got.wi ~= "*.o,*.pyc,*.tmp" then
  if got.wi == "*.o,*.pyc" then
    return L.fail("wildignore doesn't have *.tmp added yet")
  end
  return L.fail("wildignore doesn't hold *.o, *.pyc and *.tmp, in that order, yet")
end
if not L.same_lines(lines, { "*.o,*.pyc,*.tmp" }) then
  return L.fail("main.lua should print one line: vim.o.wildignore")
end
-- The printed line must be read from the option, not typed in: run it
-- again with *.pyc stored as *.pyo whenever wildignore is set, so it
-- prints *.o,*.pyo,*.tmp. A print("*.o,*.pyc,*.tmp") still prints .pyc.
-- Only judged when the swap took (vim.o and vim.opt both go through
-- nvim_set_option_value; vim.cmd doesn't).
local swap = [[
local set_option = vim.api.nvim_set_option_value
vim.api.nvim_set_option_value = function(name, value, opts)
  if name == "wildignore" and type(value) == "string" then
    value = value:gsub("%*%.pyc", "*.pyo")
  end
  return set_option(name, value, opts)
end
]]
local again, again_lines, again_code = L.probe(swap .. text, report)
if again_code == 0 and again and again.wi == "*.o,*.pyo,*.tmp"
  and not L.same_lines(again_lines, { "*.o,*.pyo,*.tmp" }) then
  L.fail("main.lua should print vim.o.wildignore itself, not the list typed in")
end
