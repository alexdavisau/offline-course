+++
key = "lua-values"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "check which lines actually run, and work out each right-hand side first."
+++
# Values in Lua

## Concept

Neovim's config is written in **Lua**, a small programming language. A **value** is one piece of data. Lua has:

- numbers: `30`, `2.5`
- text, in quotes: `"hello"`
- `true` and `false`, for on and off.

`local speed = 30` stores the value 30 under the name `speed`. Later, `speed = 45` (without `local`) replaces it: a name holds one value at a time.

The right-hand side of `=` is worked out first, then stored. So `speed = speed + 5` takes what's in `speed`, adds 5, and stores the result back in `speed`.

`--` starts a **comment**: Lua ignores everything from `--` to the end of the line. Comments are notes for people.

## Example

```lua
local books = 7
books = books + 1
-- books = 0
```

Line 1 stores 7. Line 2 works out `7 + 1` and stores 8. Line 3 is a comment, so it never runs.

At the end, `books` holds **8**.

## Try it

Predict the result. After these three lines, what is `cups`?

```lua
local cups = 2
cups = cups + 3
-- cups = 10
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5. 10 (running the comment) and 2 (forgetting the second line) fail.
