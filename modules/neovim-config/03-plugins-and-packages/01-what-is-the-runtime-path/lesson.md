+++
key = "what-is-the-runtime-path"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the one in|the file in|the one from|the file from|from|in)\s+)?(the\s+)?(config/nvim(/lua/tips(\.lua)?)?/?(\s+(one|folder))?|config(\s+(one|folder))?|first(\s+(one|folder))?|config\s+folder[’']?s(\s+(one|file))?)'''
match = "regex"
hint = "Neovim searches the folders in order and stops at the first match."
+++
# What the runtime path is

## Concept

Neovim's files live in more than one folder: your config folder, the folders that hold plugins, and Neovim's own. The **runtime path** is Neovim's ordered list of the folders it searches. Your config folder comes first; Neovim's own folder comes last.

`require("name")` loads a Lua file by name. Neovim goes down the list, folder by folder, looking for `lua/name.lua`, and loads the **first** one it finds. It stops there: a file with the same name further down the list is never loaded.

```lua
require("colours")
```

loads `lua/colours.lua` from the first folder on the list that has one.

To see the list, run `:lua print(vim.inspect(vim.api.nvim_list_runtime_paths()))`.

## Example

The folders, in order, are `config/nvim` then `data/nvim/site`. Only `data/nvim/site` holds `lua/tips.lua`.

`config/nvim` has no `lua/tips.lua`, so the search goes on. `require("tips")` loads the file in **`data/nvim/site`**.

## Try it

The folders, in order, are `config/nvim` then `data/nvim/site`. This time **both** hold `lua/tips.lua`.

Which folder's file does `require("tips")` load? Type the folder in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `config/nvim` (also accepted: "the config folder", "config", "the first one", or the full `config/nvim/lua/tips.lua`).
