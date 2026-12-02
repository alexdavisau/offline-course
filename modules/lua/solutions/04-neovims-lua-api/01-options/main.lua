-- 1. tabstop to 4, with vim.o:
vim.o.tabstop = 4

-- 2. wildignore to "*.o" and "*.pyc", with vim.opt:
vim.opt.wildignore = { "*.o", "*.pyc" }

-- 3. Add "*.tmp" to wildignore:
vim.opt.wildignore:append("*.tmp")

-- 4. Print vim.o.tabstop, then vim.o.wildignore:
print(vim.o.tabstop)
print(vim.o.wildignore)
