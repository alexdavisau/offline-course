+++
key = "what-is-a-mapping"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "each press of the key runs the whole action once."
+++
# What a mapping is

## Concept

A **mapping** says: "in this mode, when I press these keys, do that instead". A config makes one like this:

```lua
vim.keymap.set("n", "W", "dw")
```

That line is a **call**: the name of something Neovim can do, `vim.keymap.set`, followed by brackets holding its **inputs**, separated by commas. This call has three inputs:

1. the mode: `"n"` is Normal mode;
2. the keys you'll press: `"W"`;
3. the action, what Neovim does instead: here the keys `dw`.

So after this line, pressing `W` in Normal mode does exactly what `dw` does. Each press runs the action once.

## Example

A config has `vim.keymap.set("n", "=", "dw")`. The cursor is at the start of a line reading `one two three`. You press `=` once: Neovim runs `dw`, and the line reads `two three`.

## Try it

A config has this mapping:

```lua
vim.keymap.set("n", "-", "dd")
```

A file has 5 lines. You're on line 2 in Normal mode and press `-` twice. How many lines are left? Type a whole number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

What does `dd` do, and how many times does it run?

## Check

The answer must be the number 3. 5 (the mapping did nothing) and 4 (it ran once) fail.
