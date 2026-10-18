-- Your config file. Neovim runs it once, as it starts.

require("settings")

-- Ready-made: removes the spaces at the ends of the lines of the file being saved.
local function trim_spaces()
  local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  for i, line in ipairs(lines) do
    lines[i] = (line:gsub("%s+$", ""))
  end
  vim.api.nvim_buf_set_lines(0, 0, -1, false, lines)
end

-- Your leader, keymaps and autocommand go below.
vim.g.mapleader = " "
vim.keymap.set("n", "<leader>w", "<cmd>w<cr>")
vim.keymap.set("n", "<leader>n", "<cmd>set relativenumber!<cr>")
vim.keymap.set("i", "jk", "<Esc>")
vim.api.nvim_create_autocmd("BufWritePre", { callback = trim_spaces })

-- Load greet, set it up, and map <leader>g below.
vim.cmd.packadd("greet")
require("greet").setup({ greeting = "Welcome", name = "Sam" })
vim.keymap.set("n", "<leader>g", "<cmd>Greet<cr>")
