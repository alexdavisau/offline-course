-- 1. wildignore to "*.o" and "*.pyc", with vim.opt:
vim.opt.wildignore = { "*.o", "*.pyc" }

-- 2. Add "*.tmp" to wildignore:
vim.opt.wildignore:append("*.tmp")

-- 3. Print vim.o.wildignore:
print(vim.o.wildignore)
