+++
key = "require-a-file"
work_area = "neovim"
editable = ["config/nvim/init.lua", "config/nvim/lua/settings.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Splitting your config into files

## Concept

A long config is easier to read in several files. Put each one in the `lua` folder inside your config folder, as `lua/<name>.lua`, and load it from `init.lua` with `require`:

```lua
require("keys")
```

loads `config/nvim/lua/keys.lua`, running it from top to bottom, just as if its lines were in `init.lua`.

`require` takes only the name: no `lua/` in front and no `.lua` at the end. Neovim adds both itself, as it searches the runtime path. A dot in the name means a folder, so `require("a.b")` looks for `lua/a/b.lua`.

## Example

A config folder holds `init.lua` and `lua/colours.lua`. With

```lua
require("colours")
```

in `init.lua`, every line of `lua/colours.lua` runs at start.

## Try it

This lesson's config folder already has `lua/settings.lua`, which sets two options. The Neovim panel has `config/nvim/init.lua` open: on the empty line, load `settings.lua`.

Save and quit with `:wq`, press **Reopen** (the cursor's line is now highlighted), then press **Check**. Press **Reset** to start again.

## Hint

Neovim adds the folder and the ending itself. Give `require` the name alone.

## Check

The config must start without an error, `settings` must have been loaded with `require`, and its options (`cursorline` on, `scrolloff` 3) must be set. `require("settings.lua")`, `require("lua/settings")` and `require("lua.settings")` fail with Neovim's "not found" error and a fix.
