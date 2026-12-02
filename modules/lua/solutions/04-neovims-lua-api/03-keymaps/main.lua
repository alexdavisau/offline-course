-- 1. Make Space the leader key:
vim.g.mapleader = " "

-- 2. Map <leader>n in Normal mode to switch number on and off:
vim.keymap.set("n", "<leader>n", function()
  vim.o.number = not vim.o.number
end)

-- Ready made: presses Space then n twice, as if typed, and prints number.
local function press(keys)
  vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes(keys, true, false, true), "x", false)
end
press(" n")
local first = vim.o.number
press(" n")
print("after one press: " .. tostring(first))
print("after two: " .. tostring(vim.o.number))
