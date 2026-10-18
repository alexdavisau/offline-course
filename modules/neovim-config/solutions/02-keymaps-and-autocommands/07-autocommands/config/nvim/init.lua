-- Ready made: removes the spaces at the ends of the current file's lines.
local function trim_spaces()
  local view = vim.fn.winsaveview()
  vim.cmd([[keeppatterns %s/\s\+$//e]])
  vim.fn.winrestview(view)
end

-- Run trim_spaces just before every write:
vim.api.nvim_create_autocmd("BufWritePre", { callback = trim_spaces })

