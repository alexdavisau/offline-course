+++
key = "where-config-lives"
work_area = "answer"

[check]
type = "answer"
expected = '''(/home/sam|~)/\.config/nvim/init\.(lua|vim)'''
match = "regex"
hint = "XDG_CONFIG_HOME isn't set, so start from the home folder and follow the rule in Concept, one folder at a time."
+++
# Where the config lives

## Concept

Neovim reads `init.lua` from its **config folder**. Which folder that is depends on an **environment variable**, a setting your system passes to every program it starts:

- if `XDG_CONFIG_HOME` is set, the config folder is `$XDG_CONFIG_HOME/nvim` (the variable's value, then `/nvim`);
- if it isn't set, the config folder is `~/.config/nvim`. `~` is short for your home folder, and `.config` starts with a dot, which makes it a hidden folder.

Older configs use `init.vim` instead, written in Vimscript, Vim's own language. This course uses `init.lua`.

In this course each lesson has its own config folder, `config/nvim`, inside the lesson's working copy (the course sets `XDG_CONFIG_HOME` for you). So your own Neovim config is never read or touched.

## Example

Kim has set `XDG_CONFIG_HOME` to `/data/kim/settings`. Her config folder is that value with `/nvim` after it, so Neovim reads:

```
/data/kim/settings/nvim/init.lua
```

## Try it

Sam's home folder is `/home/sam`, and `XDG_CONFIG_HOME` isn't set. What's the full path of the file Neovim reads as it starts?

Type the path in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Two folders sit between Sam's home folder and `init.lua`.

## Check

The answer must be `/home/sam/.config/nvim/init.lua`. `~/.config/nvim/init.lua` passes too, and so does `init.vim` in place of `init.lua` (the older Vimscript name). Paths that leave out `.config` or `nvim` fail.
