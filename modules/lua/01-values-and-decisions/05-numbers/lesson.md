+++
key = "numbers"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Numbers and sums

## Concept

Numbers need no quotes, and Lua does sums with them:

| Sign | Means | Example | Gives |
| --- | --- | --- | --- |
| `+` `-` | add, take away | `7 - 2` | 5 |
| `*` | times | `7 * 2` | 14 |
| `/` | divide | `7 / 2` | 3.5 |
| `%` | the remainder after dividing | `7 % 2` | 1 |

`*`, `/` and `%` are worked out before `+` and `-`, as in maths, and brackets come first of all: `(1 + 2) * 3` is 9.

`/` always divides exactly, so its result can have a fraction. `math.floor(x)` rounds `x` down to a whole number: `math.floor(3.5)` is 3.

## Example

Seventeen biscuits shared by four people:

```lua
local biscuits = 17
print(biscuits / 4)
print(math.floor(biscuits / 4))
print(biscuits % 2)
```

Output:

```
4.25
4
1
```

The last line is 1, so 17 is an odd number.

Copy it into the editor and press **Run** to see it for yourself.

## Try it

A tab stop sits every `tabstop` columns. `main.lua` stores a window width in `columns` and the tab width in `tabstop`. Make it print two whole numbers, one per line:

1. how many whole tab stops fit in `columns`;
2. how many columns are left over after them.

Work both out from the variables: the check also tries other widths.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The first number must be whole: `/` alone leaves a fraction.

## Check

`main.lua` must print `19` then `2`, and nothing else. The check also runs a copy with `columns = 93` and `tabstop = 8`, which must print `11` then `5`, so typed-in numbers fail.
