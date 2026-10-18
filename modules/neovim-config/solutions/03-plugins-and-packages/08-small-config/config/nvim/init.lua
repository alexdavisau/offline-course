-- My Neovim config.

-- Chapter 1: options, now in lua/settings.lua.
require("settings")

-- A ready-made function: it removes spaces and tabs at the ends of lines.
local function trim_spaces()
  local view = vim.fn.winsaveview()
  vim.cmd([[keeppatterns %s/\s\+$//e]])
  vim.fn.winrestview(view)
end

-- 1. Space as the leader:
vim.g.mapleader = " "

-- 2. Mappings: <leader>w saves, <leader>n switches relative numbers, jk leaves Insert mode:
vim.keymap.set("n", "<leader>w", "<cmd>w<cr>")
vim.keymap.set("n", "<leader>n", "<cmd>set relativenumber!<cr>")
vim.keymap.set("i", "jk", "<Esc>")

-- 3. Trailing spaces trimmed on every save:
vim.api.nvim_create_autocmd("BufWritePre", { callback = trim_spaces })

-- Chapter 3:
-- 1. Move the chapter 1 options into lua/settings.lua, and require it.
-- 2. Load greet (it's in pack/course/opt/) and set it up.
vim.cmd.packadd("greet")
require("greet").setup({ greeting = "Welcome", name = "Alex" })
-- 3. Map <leader>g to say hello.
vim.keymap.set("n", "<leader>g", "<cmd>Greet<cr>")
