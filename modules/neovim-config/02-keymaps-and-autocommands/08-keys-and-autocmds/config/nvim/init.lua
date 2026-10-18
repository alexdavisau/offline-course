-- My first config. Neovim runs it every time it starts.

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


-- Map <leader>w to save, and <leader>n to switch relative numbers:



-- Make jk in Insert mode leave Insert mode:


-- Run trim_spaces just before every write:

