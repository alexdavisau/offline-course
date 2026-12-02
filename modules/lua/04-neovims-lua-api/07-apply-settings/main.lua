-- Ready made: a headless test of the settings module.
local settings = require("settings")

-- 1. Applies the settings, with no overrides:
settings.apply({})

-- 2. Tests them with assert: line numbers and relative numbers on, tabs
--    and indents 4 columns made of spaces, and the sign column always shown.
assert(vim.o.number == true, "number should be on")
assert(vim.o.relativenumber == true, "relativenumber should be on")
assert(vim.o.tabstop == 4, "tabstop should be 4")
assert(vim.o.shiftwidth == 4, "shiftwidth should be 4")
assert(vim.o.expandtab == true, "expandtab should be on")
assert(vim.o.signcolumn == "yes", "signcolumn should be yes")

-- 3. Last, prints settings applied:
print("settings applied")
