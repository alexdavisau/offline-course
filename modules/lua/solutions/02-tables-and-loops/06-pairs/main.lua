local settings = { number = true, tabstop = 4, signcolumn = "yes" }

-- Print each setting as name = value:
for name, value in pairs(settings) do
  print(name .. " = " .. tostring(value))
end
