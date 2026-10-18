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

Most single keys already do something in Normal mode. So configs start their own mappings with a **leader**: a prefix key you choose, pressed before the mapping's key.

A mapping writes the leader as `<leader>`. You choose it with `vim.g.mapleader`, giving it the key itself as text:

```lua
vim.g.mapleader = ","
vim.keymap.set("n", "<leader>d", "dd")
```

Now `,` then `d` deletes a line.

Set the leader **before** the mappings that use it. Neovim swaps in the leader when each mapping is made, so a mapping made earlier keeps the old leader, `\`.

The leader is the key itself between quotes, not its name: `"<Tab>"` would be five letters of text.

## Example

```lua
vim.g.mapleader = ";"
vim.keymap.set("n", "<leader>q", "<cmd>quit<cr>")
```

After a restart, pressing `;` then `q` quits.

## Try it

The Neovim panel has `config/nvim/init.lua` open. On the empty lines:

1. make Space the leader;
2. make `<leader>n` in Normal mode run the command given in the comment, `<cmd>set relativenumber!<cr>` (the `!` switches the option on or off).

Save and quit with `:wq`, press **Reopen**, then try Space then `n`: the relative numbers come and go. Press **Check**. Press **Reset** to start again.

## Hint

The order of the two lines matters. And the leader is the Space key itself, typed between the quotes.

## Check

`vim.g.mapleader` must be a single space, and pressing Space then `n` in Normal mode must switch `relativenumber`. A leader set after the mapping fails ("made before the leader was set"), and so does `"<Space>"` as the leader.
