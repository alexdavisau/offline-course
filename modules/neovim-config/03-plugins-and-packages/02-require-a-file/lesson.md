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
# Splitting a config into files

## Concept

A long `init.lua` is easier to keep tidy in several files. Put each file in the config folder's `lua/` folder, as `lua/<name>.lua`, and load it from `init.lua` with:

```lua
require("<name>")
```

`require` takes just the name: no `lua/` in front and no `.lua` at the end. It looks for `lua/<name>.lua` along the runtime path, and the config folder comes first, so it finds your file there. The file's lines then run, just as if they were in `init.lua`.

## Example

`config/nvim/lua/keys.lua` holds a few mappings. This line in `config/nvim/init.lua` makes them, each time Neovim starts:

```lua
require("keys")
```

## Try it

`config/nvim/lua/settings.lua` already sets some options:

```lua
-- settings: a few options, kept in their own file.
vim.o.number = true
vim.o.cursorline = true
vim.o.wrap = false
```

Make `config/nvim/init.lua` load it, on the empty line under the comment. Save and quit with `:wq`, then press **Reopen**: line numbers show and the cursor's line is highlighted. Then press **Check**. Press **Reset** to go back to the starting files.

## Hint

`require` wants the name the file is known by, not its path.

## Check

Neovim must start without an error, `settings` must have been loaded with `require`, and its three options (`number` on, `cursorline` on, `wrap` off) must be set. `require("settings.lua")`, `require("lua/settings")` and `require("lua.settings")` fail with a message that names the fix.
