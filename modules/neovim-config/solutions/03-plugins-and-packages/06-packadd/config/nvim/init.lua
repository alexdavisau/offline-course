-- Your config file. Neovim runs it once, as it starts.

-- Load greet on the empty line below:
vim.cmd.packadd("greet")
require("greet").setup({ name = "Sam" })
