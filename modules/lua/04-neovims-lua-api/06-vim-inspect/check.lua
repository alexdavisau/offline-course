-- Checks the vim-inspect lesson: main.lua prints vim.inspect(opts), then
-- vim.inspect of the wildignore list from vim.opt.wildignore:get().
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local function inspected(...)
  local out = {}
  for _, t in ipairs({ ... }) do
    for line in vim.inspect(t):gmatch("[^\n]+") do
      out[#out + 1] = vim.trim(line)
    end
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
    return L.fail("main.lua still prints a table's address: show it with vim.inspect")
  end
end
local opts = { tabstop = 4, number = true }
local list = { "*.o", "*.pyc" }
if not L.same_lines(lines, inspected(opts, list)) then
  if L.same_lines(lines, inspected(opts)) then
    return L.fail("main.lua shows opts, but not the wildignore list yet")
  end
  if L.same_lines({ unpack(lines, 1, #inspected(opts)) }, inspected(opts)) then
    return L.fail("after opts, main.lua should show the list that vim.opt.wildignore:get() gives back, and nothing else")
  end
  return L.fail("main.lua doesn't print what vim.inspect gives for opts first yet")
end
-- Try other values, so typed-in text fails.
local changed = L.set_local(text, "opts", "{ tabstop = 8, list = true }")
if not changed then
  return L.fail("keep the line local opts = { ... } at the top of main.lua")
end
local s, e = changed:find("vim%.opt%.wildignore%s*=%s*%b{}")
if not s then
  return L.fail("keep the line that sets vim.opt.wildignore near the top of main.lua")
end
changed = changed:sub(1, s - 1) .. 'vim.opt.wildignore = { "*.log" }' .. changed:sub(e + 1)
local _, again = L.probe(changed, "")
if not L.same_lines(again, inspected({ tabstop = 8, list = true }, { "*.log" })) then
  L.fail("show opts and the list themselves with vim.inspect, don't type their text in")
end
