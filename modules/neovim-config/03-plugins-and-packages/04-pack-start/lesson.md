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
# Packages that load at start

## Concept

Neovim can install plugins itself, with no extra tool, as **packages**. A package is a folder:

```
pack/<group>/start/<plugin>/
```

inside the data folder's `site` (in this course, `data/nvim/site`), or inside the config folder. `<group>` is any name you choose for a set of plugins, and `<plugin>` is the plugin's own folder, holding its `plugin/` and `lua/` folders. Every plugin under a `start` folder joins the runtime path and loads as Neovim starts.

Two commands make a file in folders that don't exist yet:

- `:e <path>` opens (edits) the file at that path, even a new one;
- `:w ++p` saves it, making any missing folders on the way.

## Example

A plugin `tidy`, in a group called `extras`:

```
:e data/nvim/site/pack/extras/start/tidy/plugin/tidy.lua
```

Press `i`, type `vim.o.wrap = false`, press `Esc`, then `:w ++p`. From the next start, long lines don't wrap.

## Try it

Create a plugin `hello`, in a group `mine`, whose start-up file is:

```
data/nvim/site/pack/mine/start/hello/plugin/hello.lua
```

and holds the line `vim.g.hello = "loaded"`.

Open it with `:e` and that path (paths start from the lesson's working copy), type the line, press `Esc`, and save with `:w ++p`. Then quit with `:q` and press **Reopen**, which opens `config/nvim/init.lua` again with your plugin loaded. Then press **Check**. Press **Reset** to start again: it deletes the plugin too.

## Hint

Check the folders in the path, one by one: the plugin's start-up file sits in `plugin/`, inside the plugin's own folder, inside `start`.

## Check

After Neovim starts, a plugin file under `pack/<group>/start/<plugin>/plugin/` must have run and set `vim.g.hello` to `"loaded"`. The check runs that file again with `vim.g.hello` cleared, so the line must come from the plugin, not from `init.lua`. The config folder's `config/nvim/pack/…` also passes. A plugin under `opt/`, one with no `<plugin>` folder inside `start`, and one outside `site` each fail with their own message.
