+++
key = "joining-text"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Joining text with ..

## Concept

Text in quotes is called a **string**. Double quotes `"…"` and single quotes `'…'` both make one.

`..` (two dots) **joins** two values into one string:

```lua
local animal = "wombat"
print("A " .. animal .. " digs")
```

This shows `A wombat digs`. `..` adds no spaces of its own, so put them inside the quotes.

A number joins too, and turns into text: `3 .. " legs"` gives `"3 legs"`.

`true`, `false` and `nil` don't join. `"on: " .. true` stops with *attempt to concatenate a boolean value*. Wrap such a value in `tostring(…)` first, which turns any value into text: `"on: " .. tostring(true)` gives `"on: true"`.

## Example

```lua
local name = "Kim"
local cups = 2
print(name .. " drinks " .. cups .. " cups")
```

Output:

```
Kim drinks 2 cups
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` stores the name of a Neovim setting in `option`, and whether it's on in `enabled`. Below them, make the file print:

```
wrap is true
```

Build the line from `option` and `enabled`: if they held `"list"` and `false`, it would print `list is false`.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** shows *attempt to concatenate*, look at which value is `true` or `false`: it needs `tostring` before it can join.

## Check

`main.lua` must print `wrap is true`. The check also runs a copy with `option` set to `"list"` and `enabled` set to `false`, which must print `list is false`, so typed-in words fail. `print` with commas between the values passes too, since Neovim's `print` puts a space between them.
