+++
key = "what-is-the-runtime-path"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|from)\s+)?(the\s+)?(config/nvim/?(lua/tips\.lua)?|config|first)(\s+(folder|one))?(\s+(folder|one))?(\s+in\s+the\s+list)?'''
match = "regex"
hint = "Neovim searches the folders in order and stops at the first one that has the file."
+++
# The runtime path

## Concept

When Neovim needs a file, such as a Lua file your config asks for, it searches an ordered list of folders: the **runtime path**. Your config folder comes first, and Neovim's own folder of built-in files comes last. Folders for plugins sit in between, such as the data folder's `site` (in this course, `data/nvim/site`).

`require("x")` loads the Lua file `lua/x.lua`. Neovim looks for it in each folder of the runtime path, in order, and loads it from the **first** folder that has it. It stops looking there, so a file of the same name further down the list is never loaded.

`vim.api.nvim_list_runtime_paths()` gives the list, in order.

## Example

The folders, in order, are `config/nvim` then `data/nvim/site`. Only `data/nvim/site` holds `lua/colours.lua`.

`require("colours")` looks in `config/nvim` first and finds nothing, so it carries on and loads **`data/nvim/site`**'s file.

## Try it

Predict the result. The folders, in order, are `config/nvim` then `data/nvim/site`. **Both** hold `lua/tips.lua`.

Which folder's file does `require("tips")` load? Type the folder in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the config folder: `config/nvim`, "the config folder" and "the first one" all pass. `data/nvim/site` fails.
