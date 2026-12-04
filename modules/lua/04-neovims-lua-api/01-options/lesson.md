+++
key = "options"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Options from Lua: vim.o

## Concept

Neovim's settings are called **options**. `vim.o`, a table Neovim provides, reads and sets them:

```lua
vim.o.scrolloff = 5
print(vim.o.scrolloff)
```

Each option holds one kind of value: a number (`scrolloff`), `true` or `false` for one that is on or off (`list`), or a string (`background`). Give it another kind, such as `"5"` for a number, and the file stops with an error (Neovim 0.12 says *expected number, got string*). A misspelt name stops it with *Unknown option*.

`nvim -l` runs your file inside a real Neovim with no window, so these are its real options.

## Example

```lua
print(vim.o.background)
vim.o.background = "light"
print(vim.o.background)
```

Output:

```
dark
light
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

In `main.lua`:

1. set `tabstop` to 4;
2. turn `wrap` off;
3. print `vim.o.tabstop`, then `vim.o.wrap`.

**Run** should print:

```
4
false
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

A number and `false` go without quotes.

## Check

After `main.lua` runs, `tabstop` must be 4 and `wrap` must be off, and the file must print the two lines above. The check runs it a second time with each setting shifted (`tabstop` set 2 higher, `wrap` the other way), where it must print `6` and `true`: so the lines must be read from `vim.o`, not typed in.
