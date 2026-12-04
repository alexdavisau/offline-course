+++
key = "ipairs"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Looping over a list: ipairs

## Concept

A **loop** runs the same lines once for each item. `for … in ipairs(list)` walks a list in order:

```lua
for i, dish in ipairs(menu) do
  print(dish)
end
```

Each time round, `i` holds the position (1, 2, 3…) and `dish` the item there. The lines between `do` and `end` run once per item, then the program carries on after `end`. You choose the two names; they exist only inside the loop.

`ipairs` stops at the first gap (`nil`), and skips names: it's for the numbered part only.

When you don't need the position, the convention is to call it `_`, a name that says "not used":

```lua
for _, dish in ipairs(menu) do
```

## Example

```lua
local days = { "Mon", "Tue" }
for i, day in ipairs(days) do
  print(i .. ". " .. day)
end
```

Output:

```
1. Mon
2. Tue
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` has a list of plugins. Below it, print one line per plugin, in order, in this form:

```
plugin 1 of 3: greet
plugin 2 of 3: clock
plugin 3 of 3: notes
```

Work the numbers out from the list: the check also runs a copy with two plugins.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The middle number is the same on every line: the list's length.

## Check

`main.lua` must print exactly the three lines above. A copy whose list is `"tree", "git"` must print `plugin 1 of 2: tree` and `plugin 2 of 2: git`.
