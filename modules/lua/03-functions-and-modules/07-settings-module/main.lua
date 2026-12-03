-- Ready made: tries out the settings module.
local settings = require("settings")

-- 1. Merges { tabstop = 2, shiftwidth = 2 }, and prints the result as
--    name = value lines, sorted by name.
local merged = settings.merge({ tabstop = 2, shiftwidth = 2 })
local names = {}
for name in pairs(merged) do
  names[#names + 1] = name
end
table.sort(names)
for _, name in ipairs(names) do
  print(name .. " = " .. tostring(merged[name]))
end

-- 2. Merges { tabstp = 8 } through pcall, and prints the error's message.
local ok, message = pcall(settings.merge, { tabstp = 8 })
if not ok then
  print(message)
end
