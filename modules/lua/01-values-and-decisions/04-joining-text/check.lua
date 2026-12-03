-- Checks the joining-text lesson: main.lua prints "<option> is <enabled>",
-- built from both variables.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local function stopped(text, name)
  local msg = L.error_line(text, name)
  if msg:find("concatenate", 1, true) and msg:find("boolean", 1, true) then
    msg = msg .. " (true and false need tostring before they can join)"
  end
  L.fail("main.lua stopped with an error: " .. msg)
end

local lines, code, text = L.run("main.lua")
if code ~= 0 then
  return stopped(text)
end
if #lines == 0 then
  return L.fail("main.lua doesn't print anything yet: add a print(...) line at the bottom")
end
if not L.has_line(lines, "wrap is true") then
  return L.fail("main.lua doesn't print the sentence yet: check the words and the spaces around ..")
end
local changed = L.set_local(L.read("main.lua"), "option", '"list"')
changed = changed and L.set_local(changed, "enabled", "false")
if not changed then
  return L.fail("keep the lines local option = \"wrap\" and local enabled = true at the top of main.lua")
end
local again, code2, text2 = L.run((L.copy(changed)))
if code2 ~= 0 then
  return stopped(text2, "main.lua")
end
if not L.has_line(again, "list is false") then
  L.fail("build the sentence from option and enabled with .., don't type the words in")
end
