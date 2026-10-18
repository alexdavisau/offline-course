+++
key = "keymaps"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Making a keymap

## Concept

Mappings go in `init.lua`, so Neovim makes them each time it starts.

A mapping's action can be keys, as in **What a mapping is**, or a **command**: the kind you type after `:`, such as `w` or `help`. Write a command as `<cmd>…<cr>`:

```lua
vim.keymap.set("n", "<F9>", "<cmd>quit<cr>")
```

Names in angle brackets are **special keys**: `<cr>` is Enter (cr is short for carriage return), `<Esc>` is Escape and `<Space>` is the space bar. `<cmd>` starts a command without showing it at the bottom. Capitals don't matter inside the brackets: `<CR>` and `<cr>` are the same key.

You can also type the colon yourself, `":quit<cr>"`. Either way, the command needs `<cr>` at the end, just as you'd press Enter.

## Example

```lua
vim.keymap.set("n", "M", "<cmd>help<cr>")
```

After `:wq` and **Reopen**, pressing `M` in Normal mode opens Neovim's help, as if you'd typed `:help` and pressed Enter. (`:q` closes it again.)

## Try it

In `config/nvim/init.lua`, on the empty line under the comment, make Normal-mode `Q` save the file.

Save and quit with `:wq`, then press **Reopen**. To try your mapping, change something (`x` deletes a character), then press `Q`: the file is saved, and the bottom line says it was written. Press `u` to undo the change, then `Q` again. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Saving is the command `:w`. In a mapping, a command needs `<cr>` at the end, or Neovim waits for you to press Enter.

## Check

The check opens a scratch text file, changes it, and presses `Q` in Normal mode: the file on disk must now hold the change. `<cmd>w<cr>`, `:w<CR>`, `<cmd>write<cr>` and a Lua function all pass. A mapping in Insert mode, or `":w"` without `<cr>`, fails with a message that names the fix.
