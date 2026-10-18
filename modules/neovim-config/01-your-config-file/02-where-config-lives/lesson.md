+++
key = "where-config-lives"
work_area = "answer"

[check]
type = "answer"
expected = '[\x22\x27\x60]?(/home/sam|~)/\.config/nvim/init\.(lua|vim)[\x22\x27\x60]?'
match = "regex"
hint = "start from the home folder, add the hidden config folder, then Neovim's own folder, then the file."
+++
# Where the config lives

## Concept

Neovim's config file is called `init.lua` (the `.lua` says it's written in Lua, a small programming language). Neovim looks for it in its **config folder**:

- if the setting `XDG_CONFIG_HOME` names a folder, the config folder is `nvim` inside that folder;
- if it isn't set, the config folder is `.config/nvim` inside your home folder, written `~/.config/nvim`. The `.` at the start of `.config` makes it a hidden folder.

So with nothing set, the file is `~/.config/nvim/init.lua`. Older configs are written in Vimscript instead and called `init.vim`, in the same place.

In this course each lesson has its own config folder, `config/nvim`, in the lesson's working folder. Your own config is never read or changed.

## Example

Ana's computer has `XDG_CONFIG_HOME` set to `/home/ana/settings`. Her config folder is `/home/ana/settings/nvim`, and Neovim reads `/home/ana/settings/nvim/init.lua` at start.

## Try it

Sam's home folder is `/home/sam`, and `XDG_CONFIG_HOME` isn't set. What's the full path of the file Neovim reads at start? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

The config folder is hidden, so its name starts with a dot, and the `nvim` folder sits inside it.

## Check

The answer must be `/home/sam/.config/nvim/init.lua`. `~/.config/nvim/init.lua` passes too, and so does `init.vim` in place of `init.lua`. `/home/sam/nvim/init.lua` and `/home/sam/.config/init.lua` fail.
