vim.g.loaded_greet = true
vim.api.nvim_create_user_command("Greet", function() require("greet").hello() end, {})
