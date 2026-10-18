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
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Packages that wait

## Concept

A plugin under `pack/<group>/opt/<name>` doesn't load at start. It waits until you load it with the command:

```
:packadd <name>
```

`:packadd` adds the plugin to the runtime path and runs its `plugin/` files. Until then, `require` can't find its Lua code.

In `init.lua`, run the command from Lua with `vim.cmd.packadd("<name>")`, or `vim.cmd("packadd <name>")`: `vim.cmd` runs Neovim commands. `<name>` is the plugin's folder name inside `opt`.

`init.lua` runs from the top down, so a line that uses a plugin must come after the line that loads it.

## Example

A plugin `tidy` waits in `pack/extras/opt/tidy`. Typed in Neovim, `:packadd tidy` loads it for this session only, and its `:Tidy` command then works. In `init.lua`:

```lua
vim.cmd.packadd("tidy")
```

loads it at every start.

## Try it

This time `greet` waits in `data/nvim/site/pack/course/opt/greet/`. The starter's last line calls greet's setup, which fails: greet isn't loaded. When the Neovim panel opens, it shows the error at the bottom and waits; press `Enter` to reach the file.

On the empty line under the comment, load greet so that the setup line works. Save and quit with `:wq`, then press **Reopen**: no error this time. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Neovim runs `init.lua` from the top down: greet must be loaded on a line above its setup. In `init.lua`, a misspelt plugin name is reported as Neovim starts; typed later at `:`, a typo may do nothing and say nothing.

## Check

Neovim must start without an error, greet must be loaded (`vim.g.loaded_greet` is set by its `plugin/` file) and set up. `vim.cmd.packadd("greet")` and `vim.cmd("packadd greet")` both pass. A `packadd` below the setup line, and a misspelt name, each fail with a message that names the fix.
