-- Checks the pairs lesson: one "name = value" line per setting, any order.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local function same_set(lines, want)
  local a, b = vim.deepcopy(lines), vim.deepcopy(want)
  table.sort(a)
  table.sort(b)
  return L.same_lines(a, b)
end

local text = L.read("main.lua") or ""
local _, lines, code, out = L.probe(text, "")
if code ~= 0 then
  local msg = L.error_line(out, "main.lua")
  if msg:find("concatenate", 1, true) and msg:find("boolean", 1, true) then
    msg = msg .. " (true and false need tostring before they can join)"
  end
  return L.fail("main.lua stopped with an error: " .. msg)
end
if #lines == 0 then
  return L.fail("main.lua doesn't print anything yet: loop over settings with pairs")
end
if not same_set(lines, { "number = true", "tabstop = 4", "signcolumn = yes" }) then
  return L.fail("main.lua should print one name = value line per setting, three in all: check the spaces around =")
end
local changed, n = text:gsub("(local%s+settings%s*=%s*{)", "%1 wrap = false,", 1)
if n == 0 then
  return L.fail("keep the line local settings = { ... } at the top of main.lua")
end
local _, again = L.probe(changed, "")
if not same_set(again, { "number = true", "tabstop = 4", "signcolumn = yes", "wrap = false" }) then
  L.fail("loop over the map with pairs, don't type the lines in")
end
