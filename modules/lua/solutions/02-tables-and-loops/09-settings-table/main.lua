-- The option describer's settings, now in one table.
local settings = {
  tabstop = 4,
  number = true,
  signcolumn = "yes",
  relativenumber = true,
  expandtab = true,
  shiftwidth = 4,
}

-- 1. Copy the names into a list, and sort it.
-- 2. Print each setting as name = value, in that order.
-- 3. Last, print how many settings there are, such as 6 settings.
local names = {}
for name in pairs(settings) do
  names[#names + 1] = name
end
table.sort(names)

for _, name in ipairs(names) do
  print(name .. " = " .. tostring(settings[name]))
end

print(#names .. " settings")
