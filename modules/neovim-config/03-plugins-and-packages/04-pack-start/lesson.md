+++
key = "pack-start"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Plugins that load at start

## Concept

Neovim has its own way to install plugins, with no extra tools: **packages**. A package is a folder named `pack/<group>/`, where the group is any name you like. Inside it:

- `start/<plugin>/` holds a plugin that loads by itself at every start;
- `opt/<plugin>/` holds one that waits (next lessons).

Neovim looks for `pack/` in the `site` folder of its data folder (`data/nvim/site` in this course), and in the config folder too.

To make a new file from inside Neovim, type `:e` and its path (relative to the working folder): `:e notes/today.txt` opens an empty file there. `:w ++p` saves it and makes any missing folders on the way (`++p` for "parents").

## Example

A plugin `clock`, in the group `tools`, that loads at start:

```
data/nvim/site/pack/tools/start/clock/plugin/clock.lua
```

Each folder in turn: the data folder's `site`, `pack`, the group, `start`, the plugin's own folder, then its `plugin/` folder.

## Try it

Make a plugin called `hello`, in the group `mine`, that loads at start. In the Neovim panel, open its file:

```
:e data/nvim/site/pack/mine/start/hello/plugin/hello.lua
```

press `i` and type `vim.g.hello = "loaded"`, then `Esc`. Save and quit with `:wq ++p` (`++p` works after `:wq` too). Press **Reopen**, then **Check**. Press **Reset** to start again.

## Hint

If saving says it can't open the file, the folders don't exist yet: that's what `++p` is for.

## Check

When Neovim starts, `vim.g.hello` must be `"loaded"`. The same plugin under `config/nvim/pack/…` passes too. A file under `opt/` (it waits for `:packadd`), a path missing the plugin's own folder (`start/plugin/…`), and one outside `site` each fail with their own message.
