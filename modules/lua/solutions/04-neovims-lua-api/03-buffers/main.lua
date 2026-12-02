-- 1. Fill the current buffer with the three lines:
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "# settings", "tabstop = 8", "number = true" })

-- 2. Replace only the second line:
vim.api.nvim_buf_set_lines(0, 1, 2, false, { "tabstop = 4" })

-- 3. Print the line count, then the second line:
print(vim.api.nvim_buf_line_count(0))
print(vim.api.nvim_buf_get_lines(0, 1, 2, false)[1])
