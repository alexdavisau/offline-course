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
# Options from Lua: vim.o and vim.opt

## Concept

Neovim's settings are called **options**. `vim.o`, a table Neovim provides, reads and sets them:

```lua
vim.o.scrolloff = 5
print(vim.o.scrolloff)
```

The value must be the option's kind. A number option given `"5"` stops with *expected number, got string*, and a misspelt name stops with *Unknown option*.

Some options hold a list, kept as one string with commas. `vim.opt` works like `vim.o`, with help for those:

- `vim.opt.suffixes = { ".bak", ".old" }` sets one from a Lua list;
- `vim.opt.suffixes:append(".swp")` adds an item;
- `vim.opt.suffixes:get()` gives the items back as a Lua list.

`:` calls a function stored in the value, and passes the value itself in.

`nvim -l` runs your file inside a real Neovim with no window, so these are its real options.

## Example

```lua
vim.o.scrolloff = 5
vim.opt.suffixes = { ".bak", ".old" }
vim.opt.suffixes:append(".swp")
print(vim.o.scrolloff)
print(vim.o.suffixes)
```

Output:

```
5
.bak,.old,.swp
```

## Try it

In `main.lua`:

1. set `tabstop` to 4 with `vim.o`;
2. set `wildignore`, the files Neovim leaves out when completing file names, to the list `"*.o"` and `"*.pyc"` with `vim.opt`;
3. add `"*.tmp"` to it with `append`;
4. print `vim.o.tabstop`, then `vim.o.wildignore`.

**Run** should print:

```
4
*.o,*.pyc,*.tmp
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

`append` is called with `:` after the option, not `.`.

## Check

After `main.lua` runs, `tabstop` must be 4 and `wildignore` must hold `*.o`, `*.pyc` and `*.tmp` in that order, and the file must print the two lines above. Setting `vim.o.wildignore` to the whole string passes too: the option ends up the same.
