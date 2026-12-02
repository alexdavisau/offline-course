-- Write tab_stops here:
local function tab_stops(columns, tabstop)
  return math.floor(columns / tabstop), columns % tabstop
end

local whole, left = tab_stops(78, 4)
print(whole .. " whole, " .. left .. " left")
