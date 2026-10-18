+++
key = "leader-key"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# The leader key

## Concept

Nearly every key already does something in Normal mode, so your own mappings start with a **leader**: a prefix key you choose. Set it in `vim.g`, the table of Neovim's **global variables** (settings for the whole of Neovim and its plugins):

```lua
vim.g.mapleader = ","
```

In a mapping's keys, `<leader>` stands for it: with `,` as the leader, `<leader>q` means `,` then `q`.

A mapping reads the leader as it's made. So set the leader **before** the mappings that use it: a mapping made earlier gets the default leader, `\`.

To make Space the leader, put one space between the quotes: `" "`. (`"<Space>"` names the space bar only in a mapping's keys. As the leader it's just that text.)

## Example

```lua
vim.g.mapleader = ","
vim.keymap.set("n", "<leader>s", "<cmd>w<cr>")
```

Pressing `,` then `s` saves the file. With the two lines the other way round, `,s` does nothing: the mapping was made as `\s`.

## Try it

In `config/nvim/init.lua`, on the empty lines under the comments:

1. make Space the leader;
2. make `<leader>n` run `<cmd>set relativenumber!<cr>`. That command switches relative numbers on and off.

Save and quit with `:wq`, then press **Reopen**. Press Space then `n` a few times: the line numbers switch between real and relative. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Look at the order of your two lines: the leader line has to come first.

## Check

`vim.g.mapleader` must be a space, and pressing Space then `n` must switch `relativenumber`. A leader set after the mapping, and `"<Space>"` as the leader, each fail with their own message.
