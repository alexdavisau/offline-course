+++
key = "vim-opt"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# List options: vim.opt

## Concept

Some options hold a list, kept as one string with commas: `vim.o.suffixes` reads `.bak,~,.o,.h,…`. `vim.opt` works like `vim.o`, with help for lists. Setting it takes a Lua list, and its value has functions of its own:

- `vim.opt.suffixes = { ".bak", ".old" }` sets the list;
- `vim.opt.suffixes:append(".swp")` adds an item;
- `vim.opt.suffixes:remove(".old")` takes one out;
- `vim.opt.suffixes:get()` gives the items back as a Lua list.

The `:` is new. `value:name(x)` calls the function stored in `value` under `name`, and passes `value` itself in first, so the function knows which option to change. It's short for `value.name(value, x)`.

## Example

```lua
vim.opt.suffixes = { ".bak", ".old", ".swp" }
vim.opt.suffixes:remove(".old")
print(vim.o.suffixes)
```

Output:

```
.bak,.swp
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

In `main.lua`:

1. set `wildignore`, the files Neovim leaves out when completing file names, to the list `"*.o"` and `"*.pyc"` with `vim.opt`;
2. add `"*.tmp"` to it;
3. print `vim.o.wildignore`.

**Run** should print:

```
*.o,*.pyc,*.tmp
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Adding works through a function stored in `vim.opt.wildignore`: look at how the Concept calls one.

## Check

After `main.lua` runs, `wildignore` must hold `*.o`, `*.pyc` and `*.tmp` in that order, and the file must print it. Setting `vim.o.wildignore` to the whole string passes too: the option ends up the same. The check runs it a second time with `*.pyc` stored as `*.pyo` whenever `wildignore` is set, where it must print `*.o,*.pyo,*.tmp`: so the line must be read from the option, not typed in.
