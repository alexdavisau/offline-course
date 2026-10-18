+++
key = "autocommands"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Autocommands in your config

## Concept

A config makes an autocommand with a call that has two inputs:

```lua
vim.api.nvim_create_autocmd("BufReadPost", { callback = say_hi })
```

1. the event's name, as text;
2. a table of choices. `callback` is the code to run: a **function**, a named piece of code made with `local function say_hi() … end`.

Write the function's name **without** brackets. `say_hi()` runs the function right now, while the config is read, and hands over whatever it gives back. `say_hi` on its own hands over the function itself, for Neovim to run each time the event happens.

The function must be made above the line that uses its name.

## Example

```lua
local function say_hi()
  print("welcome back")
end

vim.api.nvim_create_autocmd("BufReadPost", { callback = say_hi })
```

From the next start, every file you open prints `welcome back`.

## Try it

The Neovim panel has `config/nvim/init.lua` open. It already has a function, `trim_spaces`, that removes the spaces and tabs at the ends of lines. On the empty line at the bottom, make an autocommand that runs `trim_spaces` just **before** every write.

Save and quit with `:wq`, press **Reopen**, then try it: add some spaces at the end of a line, and save. Press **Check**. Press **Reset** to start again.

## Hint

Pick the event that comes before a write, and hand over the function by its name, with no brackets after it.

## Check

A scratch file with spaces and a tab at the ends of its lines is written with `:write`; the file **on disk** must then have none, with its words unchanged. `callback = trim_spaces()` fails at start-up with Neovim's error and a fix, and `BufWritePost` fails because the file on disk keeps its spaces.
