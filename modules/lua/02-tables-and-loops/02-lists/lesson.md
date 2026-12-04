+++
key = "lists"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Lists

## Concept

A list keeps values in order. Square brackets with a number read one:

```lua
local days = { "Mon", "Tue", "Wed" }
print(days[3])
```

This shows `Wed`. The first item is number 1, the second 2, and so on; a number past the end gives `nil`.

Storing into a position replaces what's there:

```lua
days[1] = "Sun"
```

Now `days` holds `"Sun"`, `"Tue"` and `"Wed"`.

The number in the brackets can be any value that works out to a number: a variable, or a sum such as `days[n + 1]`.

## Example

```lua
local fruit = { "apple", "pear", "fig" }
local n = 2
print(fruit[n])
fruit[n + 1] = "plum"
print(fruit[3])
```

Output:

```
pear
plum
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` stores three file types in a list, `filetypes`. Below it:

1. print the second file type;
2. replace the third with `"sql"`;
3. print the third.

For the starter, **Run** should print `python` then `sql`. Read the items from the list: the check also runs a copy with other file types in it.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The second item is `filetypes[2]`. To replace an item, the position goes before `=`, and the new value after it.

## Check

`main.lua` must print `python` then `sql`, and leave `"sql"` third in the list. The check also runs a copy whose list is `"c", "rust", "go"`, which must print `rust` then `sql`.
