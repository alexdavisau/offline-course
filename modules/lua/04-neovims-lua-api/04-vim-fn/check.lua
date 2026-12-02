-- Checks the vim-fn lesson: system names the system Neovim runs on, from
-- vim.fn.has compared with 1.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local want
if vim.fn.has("win32") == 1 then
  want = "Windows"
elseif vim.fn.has("mac") == 1 then
  want = "macOS"
else
  want = "Linux or other"
end

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({ system = tostring(system) }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
if not got then
  return L.fail("keep the line local system at the top of main.lua")
end
if got.system == "nil" then
  return L.fail("system holds nothing yet")
end
if got.system ~= want then
  if got.system == "Windows" then
    return L.fail("system says Windows on a computer that isn't: has gives 0 for no, and 0 counts as true in Lua, so compare with 1")
  end
  return L.fail("system doesn't name the system this Neovim runs on: check the tests and the spelling of each name")
end
if not L.same_lines(lines, { want }) then
  L.fail("main.lua should print one line: system")
end
