-- Your config file. Neovim runs it once, as it starts.

-- Ready-made: removes the spaces at the ends of the lines of the file being saved.
local function trim_spaces()
  local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  for i, line in ipairs(lines) do
    lines[i] = (line:gsub("%s+$", ""))
  end
  vim.api.nvim_buf_set_lines(0, 0, -1, false, lines)
end

-- Run trim_spaces just before every write, on the empty line below:
vim.api.nvim_create_autocmd("BufWritePre", { callback = trim_spaces })
