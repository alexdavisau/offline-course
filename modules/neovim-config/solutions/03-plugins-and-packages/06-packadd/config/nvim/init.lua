-- greet is in pack/course/opt, so it waits to be loaded.
-- Load it on the empty line below, before the setup line:
vim.cmd.packadd("greet")
require("greet").setup({ greeting = "Hi" })
