local opts = { number = true, tabstop = 8 }
local name = "tabstop"

-- 1. Store 4 under tabstop.
-- 2. Add wrap, set to false.
-- 3. Print the value under the key named in name.
-- 4. Print opts.wrap.
opts.tabstop = 4
opts.wrap = false
print(opts[name])
print(opts.wrap)
