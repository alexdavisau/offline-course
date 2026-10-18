+++
key = "insert-mappings"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Insert-mode mappings

## Concept

An Insert-mode mapping works while you type. Its keys can be ordinary letters: as you type them in a row, Neovim takes them away and does the action instead.

```lua
vim.keymap.set("i", ";;", "<cr>")
```

Typing two semicolons in a row starts a new line, and the semicolons never appear. After the first `;`, Neovim waits a moment to see whether the second follows; if it doesn't, the `;` is typed as usual.

So pick keys you'd never type together in your writing.

## Example

```lua
vim.keymap.set("i", "hh", "<cr>")
```

After `:wq` and **Reopen**, you press `i` and type `onehhtwo`, then `Esc`. The file reads:

```
one
two
```

## Try it

In `config/nvim/init.lua`, on the empty line under the comment, make `jk` in Insert mode leave Insert mode, as `Esc` does.

Save and quit with `:wq`, then press **Reopen**. To try it, press `i`, type a few letters, then type `jk`: you're back in Normal mode, and no `jk` appears. Press `u` to undo the letters you typed, so they aren't saved into your config. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The action is the key you'd press yourself to leave Insert mode, written as a special key in angle brackets.

## Check

The check types `hellojk` then `x` in Insert mode on an empty line of a scratch file. With a working mapping, `jk` leaves Insert mode and `x` deletes a letter, so the line reads `hell`. Without it the line reads `hellojkx`. `<Esc>` and `<esc>` both pass. A mapping in Normal mode, or `Esc` without angle brackets, fails with its own message.
