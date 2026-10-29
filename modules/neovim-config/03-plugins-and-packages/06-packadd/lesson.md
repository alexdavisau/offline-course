+++
key = "packadd"
work_area = "neovim"
editable = [
  "config/nvim/init.lua",
  "data/nvim/site/pack/course/opt/greet/lua/greet/init.lua",
  "data/nvim/site/pack/course/opt/greet/plugin/greet.lua",
]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Packages that wait: packadd

## Concept

A package folder can also be `pack/<group>/opt/<plugin>/`. A plugin under `opt/` is **not** loaded at start. It waits until you load it with the command `:packadd <plugin>`, which adds it to the runtime path and runs its `plugin/` files.

In a config, write the command in Lua, in either form:

```lua
vim.cmd.packadd("tidy")
vim.cmd("packadd tidy")
```

`vim.cmd` runs a command, as if typed after `:`.

Until it's loaded, the plugin isn't on the runtime path, so `require` can't find its Lua files: it stops with `module '…' not found`. So the `packadd` line goes **above** any line that uses the plugin.

## Example

```lua
vim.cmd.packadd("notes")
require("notes").setup({})
```

`notes` is loaded first, so its setup can find it.

## Try it

This time `greet` waits in `data/nvim/site/pack/course/opt/greet/`. The starting `init.lua` calls its `setup`, but nothing loads greet first, so when the Neovim panel opens, it shows an error about `module 'greet' not found` at the bottom. Press Enter to get to the file.

Make the setup line work: on the empty line above it, press `i`, type a line that loads `greet` with packadd, then `Esc`. Save and quit with `:wq`, then press **Reopen**: Neovim starts with no error. Then press **Check**. Press **Reset** to start again.

## Hint

Spell the plugin's name exactly as its folder under `opt/` is spelt. In `init.lua`, Neovim reports a name it can't find; typed later, by hand, `:packadd` may say nothing at all.

## Check

Neovim must start with no error, with greet loaded (`vim.g.loaded_greet`) and set up (`did_setup`). `vim.cmd.packadd("greet")` and `vim.cmd("packadd greet")` both pass; packadd after the setup line and a misspelt name fail with Neovim's own message and a nudge.
