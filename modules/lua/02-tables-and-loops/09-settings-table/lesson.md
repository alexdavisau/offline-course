+++
key = "settings-table"
work_area = "editor"
editable = ["main.lua"]
project = true
builds_on = ["one-structure-two-uses", "maps", "length", "ipairs", "pairs", "sorting", "joining-text"]

[check]
type = "criteria"

[[check.items]]
name = "runs without errors"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "start" }
timeout_secs = 10

[[check.items]]
name = "one line per setting"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "lines" }
timeout_secs = 10

[[check.items]]
name = "sorted by name"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "sorted" }
timeout_secs = 10

[[check.items]]
name = "count line last"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "count" }
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Project: the settings table

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught to list a table of settings in a fixed order.

It carries on from **Values and decisions**: the option describer's settings now sit in one table, `settings`, with three more added. `colorcolumn` has gone: it held `nil`, and a table doesn't keep a name whose value is `nil`.

## Example

One step of it, on a different table: copying a map's keys into a list.

```lua
local fruit = { pear = 2, fig = 5 }
local keys = {}
for name in pairs(fruit) do
  keys[#keys + 1] = name
end
print(#keys)
```

Output:

```
2
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

Below the table in `main.lua`, print every setting as `name = value`, sorted by name, and then, last, how many settings there are. For the starter, **Run** should print:

```
expandtab = true
number = true
relativenumber = true
shiftwidth = 4
signcolumn = yes
tabstop = 4
6 settings
```

The check also runs a copy with more settings in the table, so loop over it rather than typing names in.

Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting file.

## Hint

Sort the list of names, not the map. Then loop over the sorted names, and read each value from `settings` with square brackets.

## Check

Four goals. The check runs `main.lua` as it is, and a copy with `wrap = false` and `colorcolumn = "80"` added to the table (8 settings).

- **runs without errors:** both runs end without an error.
- **one line per setting:** each setting's `name = value` line is printed once, and there is no line for a setting that isn't in the table.
- **sorted by name:** the setting lines are in sorted order.
- **count line last:** the last line is `6 settings`, or `8 settings` for the copy.

It draws on: Joining text with ..; One structure, two uses: tables; Maps: values by name; Counting with #; Looping over a list: ipairs; Looping over a map: pairs; and Putting a list in order: table.sort.
