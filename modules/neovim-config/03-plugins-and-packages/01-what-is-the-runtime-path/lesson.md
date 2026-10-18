+++
key = "what-is-the-runtime-path"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)[\x22\x27\x60]?(the\s+)?(config/nvim/?|config(\s+folder)?|first(\s+(one|folder))?)[\x22\x27\x60]?(\s+folder)?'
match = "regex"
hint = "Neovim stops at the first folder in the list that has the file."
+++
# The runtime path

## Concept

Neovim keeps an ordered list of folders to search for its files, called the **runtime path**. Your config folder comes first, then folders for plugins, and Neovim's own folder comes last.

Lua code can load another Lua file with `require`:

```lua
require("notes")
```

Neovim goes down the runtime path, folder by folder, and loads `lua/notes.lua` from the **first** folder that has it. Folders further down are never looked at for that file. So a file in your config folder wins over one with the same name anywhere later in the list.

## Example

The runtime path is `config/nvim`, then `data/nvim/site`. Only `data/nvim/site` holds `lua/colours.lua`. `require("colours")` looks in `config/nvim` first, doesn't find it there, and loads the one in `data/nvim/site`.

## Try it

The folders, in order, are `config/nvim` then `data/nvim/site`. Both hold `lua/tips.lua`. Which folder's file does `require("tips")` load? Type the folder in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Both folders have the file. Where does the search start?

## Check

The answer must be `config/nvim`; "the config folder" and "the first" pass too. `data/nvim/site` fails.
