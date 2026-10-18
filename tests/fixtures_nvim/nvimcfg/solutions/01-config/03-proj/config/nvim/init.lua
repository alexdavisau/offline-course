vim.o.number = true
vim.g.mapleader = " "
require("greet").setup({ name = "Sam", greeting = "Welcome" })
vim.keymap.set("n", "<leader>g", require("greet").hello)
