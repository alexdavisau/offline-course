+++
key = "pack-start"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Packages that load at start

## Concept

Neovim finds plugins by itself, with no extra tool, when they sit in a **package** folder:

```
pack/<group>/start/<plugin>/
```

`<group>` is any name you like, for a set of plugins; `<plugin>` is the plugin's own folder. Everything under `start/` is added to the runtime path as Neovim starts, so its `plugin/` files run.

The `pack` folder lives in Neovim's **data folder**, inside `site` (normally `~/.local/share/nvim/site`; in this course, `data/nvim/site`), or in the config folder.

Two commands make a new file from inside Neovim:

- `:e <path>` opens a file, or starts a new one if there's none;
- `:w ++p` writes it, making any folders on its path that don't exist yet.

## Example

A plugin `tidy` in a group called `extras`, with one start-up file, lives at:

```
data/nvim/site/pack/extras/start/tidy/plugin/tidy.lua
```

## Try it

Make a plugin called `hello`, in a group called `mine`, that sets `vim.g.hello` to `"loaded"` as Neovim starts.

1. Type `:e data/nvim/site/pack/mine/start/hello/plugin/hello.lua` and press Enter. A new, empty file opens.
2. Press `i`, type `vim.g.hello = "loaded"`, then `Esc`.
3. Type `:w ++p` and Enter to write it, folders and all, then quit with `:q`.

Press **Reopen**: Neovim starts again, with your plugin, and opens `init.lua`. Then press **Check**. Press **Reset** to start again; it deletes the plugin too.

## Hint

If `:w` on its own complains that it can't open the file, the folders don't exist yet: that's what `++p` is for.

## Check

As Neovim starts, a plugin file under a `pack/<group>/start/<plugin>/plugin/` folder must set `vim.g.hello` to `"loaded"`. The check clears `vim.g.hello` and runs the start plugins again, so a line in `init.lua` doesn't pass. The package may be under `data/nvim/site/pack` or `config/nvim/pack`. A file under `opt/`, a missing plugin folder, and a `pack` folder outside `site` get their own messages.
