-- This lesson's config. greet is in pack/course/opt/, so it waits to be loaded.

-- Load greet on the empty line below:
vim.cmd.packadd("greet")
require("greet").setup({ greeting = "G'day" })
