+++
key = "sorting"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Putting a list in order: table.sort

## Concept

`table.sort(list)` puts a list's items in order, smallest first:

```lua
local scores = { 30, 5, 12 }
table.sort(scores)
```

Now `scores` holds 5, 12, 30. It sorts the list itself and gives back nothing, so write it on a line of its own, not after `=`.

In Neovim's Lua, strings sort letter by letter. For lower-case words that's alphabetical order. Capitals and lower-case letters can mix less neatly: most Neovim builds sort every capital first, so `"Zoe"` comes before `"amy"`, but some don't, so keep the case the same when order matters.

A map has no order to sort. To show a map's keys in order, copy them into a list with `pairs`, sort the list, then loop over it with `ipairs`.

## Example

```lua
local ages = { 41, 7, 19 }
table.sort(ages)
print(ages[1])
print(ages[2])
```

Output:

```
7
19
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` has a list of plugin names. Below it, sort the list, then print the first name and then the last, one per line.

For the starter, **Run** should print `clock` then `tree`. The check also runs a copy with other names.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

After sorting, the last name is at the position the list's length gives.

## Check

After `main.lua` runs, `plugins` must be in order, and the file must print `clock` then `tree`. A copy whose list is `"oil", "lsp", "git", "fzf", "ale"` must print `ale` then `oil`.
