-- This lesson's config.

-- 1. Make Space the leader key:
vim.g.mapleader = " "
-- 2. Make <leader>n run this command (it switches relative numbers on and off):
--    <cmd>set relativenumber!<cr>
vim.keymap.set("n", "<leader>n", "<cmd>set relativenumber!<cr>")
