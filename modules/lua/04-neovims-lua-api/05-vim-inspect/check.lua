-- Checks the vim-inspect lesson: main.lua prints vim.inspect(opts).
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local function inspected(t)
  local out = {}
  for line in vim.inspect(t):gmatch("[^\n]+") do
    out[#out + 1] = vim.trim(line)
  end
  return out
end

local text = L.read("main.lua") or ""
local _, lines, code, out = L.probe(text, "")
if code ~= 0 then
  return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
end
for _, line in ipairs(lines) do
  if line:find("^table: ") then
    return L.fail("main.lua still prints the table's address: show it with vim.inspect")
  end
end
local want = inspected({ tabstop = 4, number = true, wildignore = { "*.o", "*.pyc" } })
if not L.same_lines(lines, want) then
  return L.fail("main.lua doesn't print what vim.inspect gives for opts, and nothing else, yet")
end
local changed = L.set_local(text, "opts", "{ tabstop = 8, list = true }")
if not changed then
  return L.fail("keep the line local opts = { ... } at the top of main.lua")
end
local _, again = L.probe(changed, "")
if not L.same_lines(again, inspected({ tabstop = 8, list = true })) then
  L.fail("show opts itself with vim.inspect, don't type its text in")
end
