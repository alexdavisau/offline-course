-- Your config file. Neovim runs it once, as it starts.

-- Make Space the leader:
vim.g.mapleader = " "
-- Make <leader>n switch relative numbers on and off:
vim.keymap.set("n", "<leader>n", "<cmd>set relativenumber!<cr>")
