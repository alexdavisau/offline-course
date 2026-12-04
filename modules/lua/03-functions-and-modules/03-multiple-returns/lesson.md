+++
key = "multiple-returns"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Giving back two values

## Concept

A Lua function can return more than one value. List them after `return`, with commas:

```lua
local function min_max(a, b)
  if a < b then
    return a, b
  end
  return b, a
end
```

To keep both, put two names before `=`:

```lua
local low, high = min_max(9, 2)
```

Now `low` is 2 and `high` is 9. The values go to the names in order. A value with no name left for it is dropped, and a name with no value left for it gets `nil`.

`local x = min_max(9, 2)` keeps only the first value.

## Example

```lua
local function ends(list)
  return list[1], list[#list]
end
local first, last = ends({ "ant", "bee", "cat" })
print(first .. " to " .. last)
```

Output:

```
ant to cat
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

Write a function `tab_stops(columns, tabstop)` that returns **two** values: how many whole tab stops fit in `columns`, and how many columns are left over (as in **Numbers and sums**).

The starter's last lines call it and print both. **Run** should print:

```
19 whole, 2 left
```

Press **Run**, then **Check**. The check also calls `tab_stops` with other numbers. Press **Reset** to go back to the starting file.

## Hint

One `return` line, with the two sums separated by a comma.

## Check

`main.lua` must print `19 whole, 2 left`. The check calls `tab_stops(93, 8)`, which must return 11 and 5, and `tab_stops(16, 4)`, which must return 4 and 0.
