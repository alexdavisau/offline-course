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
# Making an autocommand

## Concept

A **function** is a named piece of code that runs when it's called. `local function name() … end` makes one, and the lines between run each time it's called.

`name()`, with brackets, runs the function **now**. `name` alone, without brackets, is the function itself, handed over so something else can run it **later**.

An autocommand is made with a call that takes two inputs, the event and a table of choices:

```lua
vim.api.nvim_create_autocmd("VimEnter", { callback = show_tip })
```

`vim.api` holds Neovim's own functions. The `callback` choice names the function to run each time the event happens, so it's handed over without brackets.

## Example

```lua
local function say_hello()
  print("hello")
end
vim.api.nvim_create_autocmd("VimEnter", { callback = say_hello })
```

After `:wq` and **Reopen**, `hello` shows at the bottom once Neovim has started.

## Try it

The starter `config/nvim/init.lua` has a ready-made function, `trim_spaces`, that removes the spaces at the ends of a file's lines. On the empty line below it, make an autocommand that runs `trim_spaces` just before every write.

Save and quit with `:wq`, then press **Reopen**. To try it, go to the empty line at the bottom, press `i`, type `abc` and three spaces, press `Esc`, then `:w`. Now press `$`: the cursor stops on the `c`, because the spaces are gone. Delete the test line with `dd` and save again with `:w`. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Hand the function over by its name, with no brackets after it.

## Check

The check writes a scratch text file whose lines end in spaces with `:write`, then reads it back from disk: the spaces must be gone **on disk**. `callback = trim_spaces()` (which runs it once, at start) and `BufWritePost` (which trims after the file is written, so the file keeps its spaces) each fail with their own message.
