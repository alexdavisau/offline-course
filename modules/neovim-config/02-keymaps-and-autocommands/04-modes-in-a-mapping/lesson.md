+++
key = "modes-in-a-mapping"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((you[’']?re|you\s+are|it[’']?s|it\s+is|i[’']?m|i\s+am)\s+)?((back\s+)?in\s+|back\s+(in|to)\s+)?(the\s+)?normal(\s+mode)?(\s+again)?'''
match = "regex"
hint = "the action is pressed for you while you're in Insert mode: think about what that key does there."
+++
# Modes in a mapping

## Concept

A mapping's first input picks the mode it works in:

- `"n"`: Normal mode;
- `"i"`: Insert mode, while you type.

A table can also hold a plain list, values with no names: `{ "n", "i" }` makes one mapping that works in both modes.

The action is pressed for you **in the mode you're in**, just as if you'd pressed those keys yourself. So this mapping:

```lua
vim.keymap.set("i", "<F5>", "<cr>")
```

presses Enter while you type, starting a new line. Keys such as `<F5>` (the F5 key at the top of the keyboard) are special keys, written in angle brackets.

## Example

```lua
vim.keymap.set("n", "<F3>", "i")
```

You're in Normal mode and press F3. The mapping presses `i` for you, so you're now in **Insert** mode, ready to type.

## Try it

Predict the result. A config has this mapping:

```lua
vim.keymap.set("i", "<F2>", "<Esc>")
```

You're in Insert mode and press F2. Which mode are you in now? Type the mode's name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be Normal mode. "Normal", "normal mode" and "You're in Normal mode" all pass, in any capitals. "Insert" fails.
