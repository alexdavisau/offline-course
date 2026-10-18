+++
key = "where-config-lives"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the file|the one at|the one in|at|in)\s+)?(/home/sam|~|\$home|\$\{home\})/\.config/nvim/init(\.lua|\.vim)?'''
match = "regex"
hint = "start from Sam's home folder, and don't miss the hidden folder or the file name."
+++
# Where the config file lives

## Concept

Neovim looks for its config file in its **config folder**, and the file is called `init.lua` (`.lua` because it's written in Lua, a small programming language).

Which folder? Neovim checks a setting called `XDG_CONFIG_HOME`, which names a folder for programs' config files:

- if it's set, the config folder is that folder followed by `/nvim`;
- if it isn't, the config folder is `.config/nvim` inside your home folder. A name starting with `.` is a hidden folder.

`~` is short for your home folder.

An older config file is called `init.vim`, written in Vimscript instead of Lua. Neovim reads either, in the same folder.

In this course, every lesson has its own config folder, `config/nvim`, inside the lesson's own files. Your own config is never touched.

## Example

Ravi's home folder is `/home/ravi`, and `XDG_CONFIG_HOME` is set to `/work/settings`.

It's set, so his config folder is `/work/settings/nvim`, and Neovim reads **`/work/settings/nvim/init.lua`** as it starts. His home folder doesn't come into it.

## Try it

Sam's home folder is `/home/sam`, and `XDG_CONFIG_HOME` isn't set.

What's the full path of the file Neovim reads as it starts? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `/home/sam/.config/nvim/init.lua`. Also accepted: `~/.config/nvim/init.lua` or `$HOME/…`, `init.vim` instead of `init.lua`, no extension, and a short lead-in such as "it's".
