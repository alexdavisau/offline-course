local opts = { tabstop = 4, number = true }
vim.opt.wildignore = { "*.o", "*.pyc" }

-- 1. Change this line so it shows what's inside opts:
print(vim.inspect(opts))

-- 2. Show the list vim.opt.wildignore:get() gives back:
vim.print(vim.opt.wildignore:get())
