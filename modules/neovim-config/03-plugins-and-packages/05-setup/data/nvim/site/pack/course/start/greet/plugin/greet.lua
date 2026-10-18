-- greet: a tiny plugin written for this course (its start-up file).
vim.g.loaded_greet = true
vim.api.nvim_create_user_command("Greet", function() require("greet").hello() end, {})
