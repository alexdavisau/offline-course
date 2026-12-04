+++
key = "length"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Counting with #

## Concept

`#` in front of a list gives how many items it has:

```lua
local seats = { "A1", "A2", "A3" }
print(#seats)
```

This shows `3`. In front of a string, `#` gives its length in bytes: `#"hello"` is 5.

The last item is always at position `#seats`, so the next free one is `#seats + 1`. That's how to add an item to the end without counting by hand:

```lua
seats[#seats + 1] = "A4"
```

`#` counts only the numbered part of a table, and is only reliable on a list with no gaps. Names don't count: `#{ size = 3 }` is 0.

## Example

```lua
local queue = { "ann", "bo" }
queue[#queue + 1] = "cy"
print(#queue)
print(queue[#queue])
```

Output:

```
3
cy
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

Below the list in `main.lua`:

1. add `"sql"` to the end of `filetypes`, using `#`, not a typed-in position;
2. print how many file types there are now.

For the starter, **Run** should print `3`, a whole number. The check also runs a copy with a longer list, so a typed-in position or count fails.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The new item's position is one more than the list's length before you add it.

## Check

`main.lua` must print `3`, with `"sql"` last in the list. A copy whose list holds four file types must print `5`, with `"sql"` fifth.
