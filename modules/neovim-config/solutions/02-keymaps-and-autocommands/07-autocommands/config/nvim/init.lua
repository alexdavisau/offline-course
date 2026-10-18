-- This lesson's config.

-- A ready-made function: it removes spaces and tabs at the ends of lines.
local function trim_spaces()
  local view = vim.fn.winsaveview()
  vim.cmd([[keeppatterns %s/\s\+$//e]])
  vim.fn.winrestview(view)
end

-- Run trim_spaces just before every write, on the empty line below:
vim.api.nvim_create_autocmd("BufWritePre", { callback = trim_spaces })
