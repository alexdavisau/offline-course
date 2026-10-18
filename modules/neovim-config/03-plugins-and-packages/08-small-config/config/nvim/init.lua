-- My config. Neovim runs it every time it starts.

-- Line numbers and relative numbers:
vim.o.number = true
vim.o.relativenumber = true

-- Tabs and indents 4 columns wide, made of spaces:
vim.o.tabstop = 4
vim.o.shiftwidth = 4
vim.o.expandtab = true

-- The sign column, always shown:
vim.o.signcolumn = "yes"

-- Ready made: removes the spaces at the ends of the current file's lines.
local function trim_spaces()
  local view = vim.fn.winsaveview()
  vim.cmd([[keeppatterns %s/\s\+$//e]])
  vim.fn.winrestview(view)
end

-- Make Space the leader:
vim.g.mapleader = " "

-- Map <leader>w to save, and <leader>n to switch relative numbers:
vim.keymap.set("n", "<leader>w", "<cmd>w<cr>")
vim.keymap.set("n", "<leader>n", "<cmd>set relativenumber!<cr>")

-- Make jk in Insert mode leave Insert mode:
vim.keymap.set("i", "jk", "<Esc>")

-- Run trim_spaces just before every write:
vim.api.nvim_create_autocmd("BufWritePre", { callback = trim_spaces })

-- Load lua/settings.lua here, once the settings above are moved into it:


-- Load greet with packadd, then set it up:



-- Map <leader>g to say hello:

