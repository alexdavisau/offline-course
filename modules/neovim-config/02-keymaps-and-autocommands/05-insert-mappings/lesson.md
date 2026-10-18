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

An Insert-mode mapping works **while you type**. When you type its keys quickly, one after the other, Neovim runs the action instead of typing them. Type the first key and then wait, and it's typed as usual.

That makes a pair of letters you never type together a handy shortcut, since your fingers don't have to leave the letters:

```lua
vim.keymap.set("i", "qw", "<Esc>u")
```

Typing `q` then `w` in Insert mode now leaves Insert mode and undoes what you typed.

## Example

With `vim.keymap.set("i", ";;", "<Esc>")` in the config, you press `i`, type `hi`, then `;` `;`. Neovim is back in Normal mode, and the line reads `hi`, with no semicolons.

## Try it

The Neovim panel has `config/nvim/init.lua` open. On the empty line, make typing `jk` in Insert mode leave Insert mode.

Save and quit with `:wq`, press **Reopen**, then try it: press `i`, type a word, then `jk`. Press **Check**. Press **Reset** to start again.

## Hint

Which mode does the mapping work in? And how is the Escape key written as an action?

## Check

In a scratch file, typing `i`, `hello`, `jk`, `x` must leave the line `hell`: `jk` left Insert mode, and `x` then deleted a letter in Normal mode. A line still reading `hellojkx` fails. `<esc>` and `<ESC>` pass, and so does a mapping for both modes, `{ "n", "i" }`.
