-- Write the function describe here, above the calls:
local function describe(name, value)
  return name .. " = " .. tostring(value)
end

print(describe("tabstop", 4))
print(describe("wrap", false))
