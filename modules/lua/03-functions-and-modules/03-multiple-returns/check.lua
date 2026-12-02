-- Checks the multiple-returns lesson: tab_stops returns the whole tab stops
-- and the columns left over.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local report = [[
local ok = type(tab_stops) == "function"
local a1, a2, b1, b2
if ok then
  a1, a2 = tab_stops(93, 8)
  b1, b2 = tab_stops(16, 4)
end
io.stdout:write("@@" .. vim.json.encode({ ok = ok, a = { tostring(a1), tostring(a2) },
  b = { tostring(b1), tostring(b2) } }) .. "\n")]]
local got, lines, code, out = L.probe(text, report)
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  if msg:find("nil value", 1, true) and msg:find("tab_stops", 1, true) then
    msg = msg .. " (write the function above the lines that call it)"
  elseif msg:find("concatenate", 1, true) and msg:find("nil", 1, true) then
    msg = msg .. " (tab_stops should return two values)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if not got or not got.ok then
  return L.fail("there's no function called tab_stops at the top level of main.lua yet")
end
if got.a[1] == "nil" then
  return L.fail("tab_stops gives nothing back: hand both values back with return")
end
if got.a[2] == "nil" then
  return L.fail("tab_stops returns only one value: list both after return, with a comma")
end
if not L.same_lines(lines, { "19 whole, 2 left" }) then
  if lines[1] and lines[1]:find("^19%.5 ") then
    return L.fail("the whole number has a fraction: round it down")
  end
  return L.fail("main.lua doesn't print 19 whole, 2 left yet")
end
if got.a[1] ~= "11" or got.a[2] ~= "5" or got.b[1] ~= "4" or got.b[2] ~= "0" then
  L.fail("tab_stops gives the wrong numbers for other values: work both out from columns and tabstop")
end
