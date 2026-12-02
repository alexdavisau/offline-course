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
  L.fail("main.lua should print one line: vim.o.wildignore")
end
