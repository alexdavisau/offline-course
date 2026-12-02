+++
key = "headless-testing"
work_area = "editor"
editable = ["main.lua", "config.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 15

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Testing headless: assert

## Concept

`nvim -l file` runs a Lua file in Neovim **headless**, with no screen, then quits. **Run** works this way (`nvim --clean -l`, which leaves your own config out), and so does every check in this course, so a program can try out a config with no one at the keyboard.

`assert(test, message)` does nothing when `test` is true. When it's false, it stops the file with `message`, and Neovim quits with an exit code of 1 instead of 0, which the program that started it can see:

```lua
assert(vim.o.wrap == false, "wrap should be off")
```

A file of asserts is a **test**: silent while all is well, and stopped with a message at the first thing that's wrong. Give every assert a message, or the failure only says `assertion failed!`.

## Example

`look.lua` sets `vim.o.wrap = true`. This `main.lua` tests it:

```lua
require("look")
assert(vim.o.wrap == false, "wrap should be off")
print("look ok")
```

**Run** stops at the assert and shows this (older Neovim versions word the first line differently):

```
E5113: Lua chunk: main.lua:2: wrap should be off
stack traceback:
	[C]: in function 'assert'
	main.lua:2: in main chunk
```

The first line holds the message; the lines under it say where the file stopped.

## Try it

The lesson has two files. `config.lua` is a small config, ready made (the editor shows only `main.lua`):

```lua
-- A small config, ready made.
vim.o.tabstop = 4
vim.o.shiftwidth = 4
vim.o.expandtab = true
```

`main.lua` loads it; below that, write three asserts, each with its own message:

1. `tabstop` is 4;
2. `expandtab` is on;
3. `shiftwidth` is the same as `tabstop`.

Then print `config ok`. With the config as it is, **Run** should print `config ok`. To see a test catch something, change the 4 in your first assert to 8 and press **Run** again; change it back before you press **Check**.

Press **Reset** to go back to the starting files.

## Hint

Each test is a comparison: `==` with the value, or with the other option.

## Check

`main.lua` must print `config ok` with the config as given. The check then runs it against four broken configs (`tabstop` 8; `tabstop` and `shiftwidth` both 8; `expandtab` off; `shiftwidth` 2): each run must stop with an error, and the message must be your own, not `assertion failed!`.
