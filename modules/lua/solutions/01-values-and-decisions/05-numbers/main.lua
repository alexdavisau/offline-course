local columns = 78
local tabstop = 4

-- Print how many whole tab stops fit in columns:
print(math.floor(columns / tabstop))

-- Print how many columns are left over after them:
print(columns % tabstop)
