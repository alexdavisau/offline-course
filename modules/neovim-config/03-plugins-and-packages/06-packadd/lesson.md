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
# Plugins that wait: packadd

## Concept

A plugin under `pack/<group>/opt/<plugin>/` isn't on the runtime path at start. It waits until you load it with the command `:packadd <plugin>`, which adds its folder to the runtime path and runs its `plugin/` files.

In `init.lua`, run a command from Lua with `vim.cmd`:

```lua
vim.cmd.packadd("sketch")
```

Until then, `require` can't find the plugin's `lua/` files, so a `setup` call fails with "module not found". Load the plugin **above** any line that uses it.

`opt` is handy for a plugin you only want sometimes: you choose when it loads.

## Example

A plugin `notes` lives in `data/nvim/site/pack/tools/opt/notes/`. This config loads it, then sets it up:

```lua
vim.cmd.packadd("notes")
require("notes").setup({ folder = "~/notes" })
```

## Try it

This time greet ships in `data/nvim/site/pack/course/opt/greet/`. The Neovim panel's `config/nvim/init.lua` already has a `setup` line, which fails at start because greet isn't loaded: press **Reopen** once to see the error.

On the empty line above it, load greet. Save and quit with `:wq`, press **Reopen** (no error now), then **Check**. Press **Reset** to start again.

## Hint

The name after `packadd` is the plugin's folder name. A misspelt name in `init.lua` stops the config with "Directory not found", so read the error if one appears.

## Check

The config must start without an error, greet must be loaded (`vim.g.loaded_greet` set by its `plugin/` file) and its `setup` must have run. `vim.cmd.packadd("greet")`, `vim.cmd("packadd greet")` and `vim.cmd("packadd! greet")` pass. Loading greet below the `setup` line fails with "module 'greet' not found", and a misspelt name with "Directory not found".
