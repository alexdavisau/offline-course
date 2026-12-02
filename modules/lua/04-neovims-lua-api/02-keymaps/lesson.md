+++
key = "keymaps"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Keymaps: vim.keymap.set

## Concept

A **mapping** makes some keys do something else. `vim.keymap.set` makes one:

```lua
vim.keymap.set("n", "<F3>", "<cmd>w<cr>")
```

- The **mode** it works in: `"n"` for Normal mode, `"i"` for Insert mode.
- The **keys**, as typed. A special key goes in angle brackets: `<F3>`, `<Space>`, `<Esc>`.
- The **action**: either keys to act out instead (`<cmd>w<cr>` runs `:w`), or a function, which Neovim calls on every press.

`<leader>` in the keys stands for the **leader key**, stored in `vim.g.mapleader`. It's a backslash unless you change it, and it must be set **before** the mappings that use it: a mapping made earlier keeps the backslash.

## Example

A function as the action. In Normal mode, `F2` draws a line down the screen at column 80, and `F4` takes it away:

```lua
vim.keymap.set("n", "<F2>", function()
  vim.o.colorcolumn = "80"
end)
vim.keymap.set("n", "<F4>", "<cmd>set colorcolumn=<cr>")
```

## Try it

At the top of `main.lua`:

1. make Space the leader key (a string holding one space);
2. map `<leader>n` in Normal mode to a function that turns `number` on when it's off, and off when it's on.

The file's last lines are ready made: they press Space then `n` twice, as if typed, and print `number` after each press. **Run** should print:

```
after one press: true
after two: false
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Order matters: the leader line goes above the mapping.

## Check

In a fresh Neovim running `main.lua`, Space then `n` must turn `number` on, and pressing it again must turn it off. Any action that does that passes, a function or `<cmd>set number!<cr>`. The leader must be a space; `"<Space>"` written as text is a different leader and gets its own message.
