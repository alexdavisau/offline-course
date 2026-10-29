+++
key = "keymaps"
work_area = "neovim"
needs_setup = "get-set-up"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Keymaps in your config

## Concept

A mapping's action can be keys, as in the last lesson, or a **command**: anything you'd type after `:`. Write a command as `<cmd>`, then the command, then `<cr>`:

```lua
vim.keymap.set("n", "<F4>", "<cmd>quit<cr>")
```

`<cmd>` means "run this command", and `<cr>` is the Enter key that finishes it. You type them letter by letter: `<`, `c`, `m`, `d`, `>`. Without the `<cr>`, the command is never finished, so it never runs.

Mappings go in `init.lua` like options, and work once Neovim has started again.

## Example

```lua
vim.keymap.set("n", "<F9>", "<cmd>help<cr>")
```

After `:wq` and **Reopen**, pressing F9 in Normal mode opens Neovim's help, just as typing `:help` and Enter does.

## Try it

Make `Q` in Normal mode save the file you're in (the command is `w`).

In `config/nvim/init.lua`, go to the empty line under the comment, press `i`, type the mapping, then `Esc`. Save and quit with `:wq`, then press **Reopen**.

Try it out in `init.lua` itself: press `G` to go to the empty line at the bottom, press `i`, type `-- testing Q`, then `Esc`, and press `Q`. Now `:q` quits straight away, with no complaint about unsaved changes, because `Q` saved the file. (The new line is a comment, so it changes nothing.) Press **Reopen**, then **Check**. Press **Reset** to start again.

## Hint

If `Q` does nothing, check the mode, the first input: Normal mode is `"n"`. If it shows `:w` at the bottom and stops, the command needs its Enter, `<cr>`.

## Check

In a new, changed file, pressing `Q` in Normal mode must write the file to disk. Any action that saves passes: `<cmd>w<cr>`, `:w<CR>`, `<cmd>write<cr>` or a Lua function.
