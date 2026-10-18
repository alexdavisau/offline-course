+++
key = "what-is-a-mapping"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "each press of - does exactly what dd would do."
+++
# What a mapping is

## Concept

A **mapping** says: "in this mode, when I press these keys, do that instead". The keys you press are the mapping's **keys**; what happens instead is its **action**.

A config makes one with `vim.keymap.set`. It's a **function call**: a name followed by brackets holding its inputs, with commas between them. This one has three inputs:

```lua
vim.keymap.set("n", "<F5>", "gg")
```

1. the mode: `"n"` is Normal mode;
2. the keys: here the F5 key, written `<F5>`; a key with a name goes in angle brackets;
3. the action: here the keys `gg`.

So in Normal mode, F5 now does what `gg` does: it jumps to the first line. Every press runs the action once.

## Example

```lua
vim.keymap.set("n", "+", "x")
```

A line reads `hello`, and the cursor is on the `h`. You press `+` three times. Each press runs `x`, which deletes one character, so the line becomes **`lo`**.

## Try it

A config has this mapping:

```lua
vim.keymap.set("n", "-", "dd")
```

A file has 5 lines. You're on line 2, in Normal mode, and you press `-` twice. How many lines are left in the file?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3.
