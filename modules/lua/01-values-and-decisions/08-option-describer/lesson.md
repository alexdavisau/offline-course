+++
key = "option-describer"
work_area = "editor"
editable = ["main.lua"]
project = true
builds_on = ["run-and-print", "local-variables", "what-is-nil", "joining-text", "numbers", "if-and-elseif", "what-counts-as-true"]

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
name = "line numbers sentence"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "numbers" }
timeout_secs = 10

[[check.items]]
name = "tab width sentence"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "tabs" }
timeout_secs = 10

[[check.items]]
name = "sign column sentence"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "signs" }
timeout_secs = 10

[[check.items]]
name = "colour column sentence"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "colours" }
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Project: the option describer

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught to describe four of Neovim's settings in plain words.

It's the start of a running project. Over the next chapters these settings move into a table, then into a module of their own, and finally into a running Neovim.

## Example

One sentence of the on-or-off kind, for a different setting:

```lua
local wrap = false
if wrap then
  print("long lines wrap")
else
  print("long lines run on")
end
```

Output:

```
long lines run on
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` stores four settings. Below them, print one sentence for each, worked out from the values:

1. `line numbers on` when `number` is `true`, and `line numbers off` when it's `false`.
2. `a tab is 4 columns`, with the number from `tabstop`.
3. `sign column: always` when `signcolumn` is `"yes"`, `sign column: never` when it's `"no"`, and `sign column: when needed` for any other value.
4. `no colour column` when `colorcolumn` holds nothing, and otherwise `colour column at` then its value, such as `colour column at 80`.

For the starter values, **Run** should print:

```
line numbers on
a tab is 4 columns
sign column: always
no colour column
```

The check also runs your code with other values. Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting file.

## Hint

`colorcolumn` starts as `nil`, so a test of the variable on its own tells you whether it holds anything.

## Check

Five goals. The check runs `main.lua` as it is and with two other sets of values: `false`, `8`, `"no"`, `"100"`, and `true`, `2`, `"auto"`, `"80"`.

- **runs without errors:** every run ends without an error.
- **line numbers sentence:** `line numbers on` or `line numbers off`, to match `number`.
- **tab width sentence:** `a tab is N columns` with `tabstop`'s number.
- **sign column sentence:** always, never or when needed, to match `signcolumn`.
- **colour column sentence:** `no colour column` for `nil`, and `colour column at 100` or `at 80` for the others.

It draws on: Running a Lua file; Storing values with local; Nothing at all: nil; Joining text with ..; Numbers and sums; Making decisions: if; and What counts as true.
