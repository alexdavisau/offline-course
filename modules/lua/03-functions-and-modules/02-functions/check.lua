-- Checks the functions lesson: describe(name, value) returns "name = value".
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[io.stdout:write("@@" .. vim.json.encode({
  kind = type(describe),
  a = type(describe) == "function" and tostring((describe("number", true))) or "",
  b = type(describe) == "function" and tostring((describe("shiftwidth", 2))) or "",
}) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  if msg:find("global 'describe'", 1, true) then
    msg = msg .. " (write the function above the lines that call it)"
  elseif msg:find("concatenate", 1, true) and msg:find("boolean", 1, true) then
    msg = msg .. " (true and false need tostring before they can join)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if not got or got.kind ~= "function" then
  return L.fail("there's no function called describe at the top level of main.lua yet")
end
if L.has_line(lines, "number = true") then
  return L.fail("describe prints its text: it should return it, and let the caller print it")
end
if got.a == "nil" then
  return L.fail("describe gives nil: hand the text back with return")
end
if not L.same_lines(lines, { "tabstop = 4", "wrap = false" }) then
  return L.fail("the two lines printed aren't tabstop = 4 and wrap = false yet: check the spaces around =")
end
if got.a ~= "number = true" or got.b ~= "shiftwidth = 2" then
  L.fail("describe doesn't give name = value for other settings: build the text from its two parameters")
end
