+++
key = "lua-values"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "a line that starts with -- is a comment, so it never runs."
+++
# Values in Lua

## Concept

A config is written in Lua, and Lua works with **values**:

- numbers, written plainly: `12`;
- text, in quotes: `"hello"`;
- `true` and `false`, for on and off (no quotes).

`local name = value` makes a **variable**, a name that holds a value: `local apples = 4` stores 4 in `apples`. A later `name = …` line, without `local`, replaces the value. The right-hand side is worked out first, so `apples = apples + 1` adds 1 to what's there.

`--` starts a **comment**: Lua ignores everything from `--` to the end of the line. Comments are notes for people.

## Example

```lua
local pears = 7
pears = pears - 2
-- pears = 100
```

Line 1 stores 7. Line 2 works out 7 − 2 and stores 5. Line 3 is a comment, so it never runs. `pears` is **5**.

## Try it

Predict the result:

```lua
local cups = 2
cups = cups + 3
-- cups = 10
```

What is `cups` after these lines? Type a whole number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Work out each line in order, and skip the comment.

## Check

The answer must be the number 5. 10 (running the comment) and 2 (forgetting the second line) fail.
