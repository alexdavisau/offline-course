+++
key = "what-is-a-mapping"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "each press of the mapped key does the action once: work out what it does to the file each time."
+++
# What a mapping is

## Concept

A **mapping** says: "in this mode, when I press these keys, do that instead". In `init.lua` you make one with:

```lua
vim.keymap.set(mode, keys, action)
```

This is a **call**: it runs `vim.keymap.set`, a function Neovim gives you, with three **inputs** in the brackets, separated by commas. You've met a call already: `print(…)`, with one input.

- `mode` picks the mode the mapping works in: `"n"` is Normal mode.
- `keys` are the keys you press.
- `action` is what happens instead: here, other keys, which Neovim presses for you.

So `vim.keymap.set("n", ",", "w")` makes `,` in Normal mode move forward one word, as `w` does.

## Example

```lua
vim.keymap.set("n", "+", "x")
```

A line reads `hello`, and the cursor is on the `h`, in Normal mode. You press `+` three times. Each press does `x`, deleting one character, so the line becomes **`lo`**.

## Try it

Predict the result. A config has this mapping:

```lua
vim.keymap.set("n", "-", "dd")
```

A file has 5 lines. You're on line 2, in Normal mode, and you press `-` twice. How many lines are left?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3. 5 (nothing happens) and 4 (only one line goes) fail.
