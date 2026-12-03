+++
key = "modules"
work_area = "editor"
editable = ["main.lua", "show.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Modules and require

## Concept

A **module** is a Lua file that other files can load. It builds a table, puts its functions and values in it, and returns the table on its last line:

```lua
-- maths.lua
local M = {}

function M.square(n)
  return n * n
end

return M
```

`function M.square(n)` stores a function under the name `square` in `M`. `M` is only the usual name inside the file.

`require` loads a module by its file name, without `.lua`, and gives back the table it returned:

```lua
local maths = require("maths")
print(maths.square(3))
```

Lua looks for `maths.lua` in the current folder. Inside Neovim it also looks in each `lua/` folder Neovim knows, and those come first. A module runs once: a second `require` hands back the same table.

## Example

With `units.lua` holding

```lua
local M = {}
function M.km(metres)
  return metres / 1000
end
return M
```

this `main.lua` prints `4.2`:

```lua
local units = require("units")
print(units.km(4200))
```

## Try it

The lesson has a module, `show.lua`, that someone wrote earlier:

```lua
-- A module of helpers for showing settings.
local M = {}

function M.line(name, value)
  return name .. " = " .. tostring(value)
end

return M
```

In `main.lua`, load `show` with `require`, and print what `show.line("tabstop", 4)` returns. **Run** should print:

```
tabstop = 4
```

Use `show.line` for the text; don't write your own copy of it in `main.lua`.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The name you give `require` has no `.lua` on the end.

## Check

`main.lua` must print `tabstop = 4`, made by `show.line`: the check also runs it beside a changed `show.lua`, and its output must change too.
