-- Ready made: stops with an error unless n is a whole number from 1 to 16.
local function check_tabstop(n)
  if type(n) ~= "number" then
    error("tabstop must be a number", 0)
  end
  if n < 1 or n > 16 or n % 1 ~= 0 then
    error("tabstop must be from 1 to 16", 0)
  end
  return n
end

local values = { 4, 0, "eight" }

-- Try each value through pcall, and print value: ok or value: message
for _, value in ipairs(values) do
  local ok, message = pcall(check_tabstop, value)
  if ok then
    print(value .. ": ok")
  else
    print(value .. ": " .. message)
  end
end
