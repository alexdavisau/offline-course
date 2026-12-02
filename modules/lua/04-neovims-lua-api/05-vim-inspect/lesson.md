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

It's the quickest way to see what a function gave back, such as `vim.opt.wildignore:get()`.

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

## Try it

`main.lua` prints the table `opts`, but only its address shows. Change the last line so that **Run** shows what's inside `opts`, readably.

Press **Run**, then **Check**. The check also tries a different `opts`. Press **Reset** to go back to the starting file.

## Hint

Either print what `vim.inspect` gives for `opts`, or hand `opts` to `vim.print`.

## Check

`main.lua` must print exactly what `vim.inspect(opts)` gives, and no `table: 0x…` line. A copy with `opts` set to `{ tabstop = 8, list = true }` must print that table instead, so typed-in text fails.
