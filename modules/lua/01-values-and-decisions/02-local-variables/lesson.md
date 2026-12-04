+++
key = "local-variables"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Storing values with local

## Concept

A **variable** is a name for a value. `local` makes a new one:

```lua
local city = "Hobart"
print(city)
```

This shows `Hobart`. A name without quotes means "the value stored under this name"; `"city"`, in quotes, is just the text city.

A value can be text, a number, or `true` or `false` (on or off, with no quotes).

Storing into the same name again, without `local`, replaces the value:

```lua
city = "Darwin"
```

Lines after it see the new value. Lines above it have already run, with the old one.

A name is made of letters, digits and `_`, and doesn't start with a digit. Capitals matter: `City` is a different name from `city`.

## Example

```lua
local count = 3
print(count)
count = count + 4
print(count)
```

The third line works out `count + 4` with the old value, then stores 7. Output:

```
3
7
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` stores 8 in `width` and prints it. Under the comment, store 2 in `width`, so the file prints:

```
8
2
```

Leave the first line and both `print(width)` lines as they are.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The new line goes between the two prints, and it doesn't need `local`: `width` already exists.

## Check

`main.lua` must print `8` then `2`, and nothing else, and `width` must hold 2 at the end. The check also runs a copy with `local width = 5` on the first line, which must print `5` then `2`, so the prints must show `width` itself, not typed-in numbers.
