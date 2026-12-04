+++
key = "counting-loops"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Counting loops: for i = 1, n

## Concept

A **numeric for** counts. This runs its lines with `i` set to 1, then 2, then 3:

```lua
for i = 1, 3 do
  print("row " .. i)
end
```

The second number is the last value, and it's included. A third number is the **step**, how much to add each time:

```lua
for n = 10, 0, -5 do
```

counts 10, 5, 0. Without a step, it's 1. If the start is already past the end, the lines don't run at all.

The numbers can be variables or sums: `for i = 1, #list do` walks positions, much as `ipairs` does.

## Example

```lua
for i = 3, 9, 3 do
  print(i)
end
```

Output:

```
3
6
9
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

With tabs `tabstop` columns wide, tab stops start at column 1, then every `tabstop` columns after it. `main.lua` stores `tabstop` and a width, `columns`.

Print the column of every tab stop that starts within the width, one per line, smallest first. For the starter (4 and 18), **Run** should print `1`, `5`, `9`, `13` and `17`.

The check also tries other values, so work them out from the variables.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

A numeric for includes its last value, and its numbers can be variables.

## Check

`main.lua` must print 1, 5, 9, 13 and 17, one per line. Copies with `tabstop = 8`, `columns = 30` (1, 9, 17, 25) and `tabstop = 3`, `columns = 10` (1, 4, 7, 10) must print theirs.
