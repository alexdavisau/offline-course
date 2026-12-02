require("config")

-- Test the config with three asserts, each with a message:
assert(vim.o.tabstop == 4, "tabstop should be 4")
assert(vim.o.expandtab == true, "expandtab should be on")
assert(vim.o.shiftwidth == vim.o.tabstop, "shiftwidth should match tabstop")

-- Then print config ok:
print("config ok")
