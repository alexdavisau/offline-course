+++
key = "lua-values"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "a line starting with -- never runs, and the right-hand side is worked out before it's stored."
+++
# Values in Lua

## Concept

A config file is written in Lua, and Lua works with **values**:

- numbers, such as `8` or `2.5`, which you can do sums with: `+`, `-`, `*` (times) and `/`;
- text, always in quotes: `"dark"`;
- `true` and `false`, for on and off. No quotes: `"true"` would be text.

`local` stores a value under a name, so you can use it later:

```lua
local level = 7
level = level - 1
-- level = 100
```

Line 1 stores 7 in `level`. Line 2 works out the right-hand side first (7 - 1 = 6), then stores 6, replacing the 7. A later `name = …` always replaces the old value.

Line 3 starts with `--`, which makes it a **comment**: a note for people. Lua skips it, so `level` stays 6.

## Example

```lua
local pens = 3
-- pens = 0
pens = pens * 4
```

The comment is skipped, then `pens * 4` is 3 × 4 = 12. At the end, `pens` holds **12**.

## Try it

Predict the result. After these three lines run, what is `cups`?

```lua
local cups = 2
cups = cups + 3
-- cups = 10
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5.
