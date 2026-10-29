+++
key = "require-a-file"
work_area = "neovim"
needs_setup = "get-set-up"
editable = ["config/nvim/init.lua", "config/nvim/lua/settings.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Splitting a config into files

## Concept

A long `init.lua` gets hard to find your way around, so a config can be split into several files. Each one goes in the `lua` folder inside the config folder, as `lua/<name>.lua`, and `init.lua` loads it with `require`:

```lua
require("keys")
```

loads `config/nvim/lua/keys.lua` and runs it, top to bottom, as if its lines were written at that spot.

Give `require` only the name: no `lua/` in front and no `.lua` at the end. `require` adds both itself, while it searches the runtime path, and your config folder is the first place it looks.

## Example

`config/nvim/lua/look.lua` holds `vim.o.cursorline = true`. With `require("look")` in `init.lua`, Neovim highlights the cursor's line once it has started again.

## Try it

This lesson comes with a second file, `config/nvim/lua/settings.lua`, ready made: it turns on line numbers and sets two other options. Make `init.lua` load it: press `i` on the empty line under the comment, type the line, then `Esc`.

Save and quit with `:wq`, then press **Reopen**: the line numbers from `settings.lua` show. Then press **Check**. Press **Reset** to start again.

## Hint

If Neovim says `module '…' not found` when it opens, look at the text inside the quotes: leave out the folder and the ending.

## Check

Neovim must start without an error, with `lua/settings.lua` loaded by `require` (`package.loaded.settings` is set) and its options set: `number` on, `scrolloff` 5, `ignorecase` on. Options copied into `init.lua` instead don't pass.
