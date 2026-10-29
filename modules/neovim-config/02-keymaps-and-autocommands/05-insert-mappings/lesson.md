+++
key = "insert-mappings"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Insert-mode mappings

## Concept

An Insert-mode mapping works while you type. Its keys can even be ordinary letters: when you type them one after the other, the action runs instead, and the letters never reach the text.

```lua
vim.keymap.set("i", "<F4>", "<cmd>write<cr>")
```

saves without leaving Insert mode.

The Escape key is written `<Esc>` in an action, in angle brackets like `<F4>` and `<cr>`: without them, `Esc` is just three letters to type.

When a mapping's keys are two letters, Neovim waits a moment after the first one, to see whether the second follows. Type a single first letter on its own and it appears after about a second.

## Example

```lua
vim.keymap.set("i", "<F5>", "<Esc><cmd>w<cr>")
```

You're typing `notes`, then press F5: Insert mode ends, the file is saved, and the text reads `notes`.

## Try it

Make `jk` in Insert mode leave Insert mode, as `Esc` does. `jk` is quick to type and hardly ever appears in real words.

In `config/nvim/init.lua`, press `i` on the empty line under the comment, type the mapping, then `Esc`. Save and quit with `:wq`, then press **Reopen**.

Try it out: press `G` to go to the empty line at the bottom, press `i`, type `-- testing`, then `jk`. Insert mode ends, and the line reads `-- testing` with no `jk` in it. Leave it with `:wq` (the comment changes nothing), press **Reopen**, then **Check**. Press **Reset** to start again.

## Hint

If `jk` stays in the text, check the mode in your mapping: it should be Insert mode's.

## Check

In a new file, typing `ihellojkx` (start typing, `hello`, `jk`, then `x`) must leave `hell`: `jk` left Insert mode, and `x` then deleted the `o`. Any action that does it passes, `<Esc>` or `<esc>`. A Normal-mode mapping and `Esc` without angle brackets get their own messages.
