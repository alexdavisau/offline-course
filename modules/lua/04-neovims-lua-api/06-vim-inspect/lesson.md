+++
key = "vim-inspect"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Seeing inside a table: vim.inspect

## Concept

`print` of a table shows only where it's kept in memory, such as `table: 0x7f3a2c01b2c8`. That says nothing about what's in it.

`vim.inspect(value)` turns any value into readable text: a table with every key and value, tables inside it too, names in sorted order and strings in quotes. Print that text to see it:

```lua
print(vim.inspect({ size = 2, tags = { "a", "b" } }))
```

shows

```
{
  size = 2,
  tags = { "a", "b" }
}
```

`vim.print(value)` does the same in one step: it prints `vim.inspect`'s text for the value.

It's the quickest way to see what a function gave back, when that's a table.

## Example

```lua
local point = { x = 3, y = 4 }
print(point)
vim.print(point)
```

Output (the first line's number differs every time):

```
table: 0x7f3a2c01b2c8
{
  x = 3,
  y = 4
}
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` holds a table, `opts`, and sets `wildignore`. Change it so that **Run** shows, readably:

1. what's inside `opts` (the last line prints only its address);
2. then the list that `vim.opt.wildignore:get()` gives back.

Press **Run**, then **Check**. The check also tries a different `opts` and a different `wildignore`. Press **Reset** to go back to the starting file.

## Hint

`print` of the list from `get()` shows an address too: it's a table like any other.

## Check

`main.lua` must print exactly what `vim.inspect(opts)` gives, then what `vim.inspect` gives for the `wildignore` list, and no `table: 0x…` line. A copy with `opts` set to `{ tabstop = 8, list = true }` and `wildignore` to `*.log` must print those instead, so typed-in text fails.
