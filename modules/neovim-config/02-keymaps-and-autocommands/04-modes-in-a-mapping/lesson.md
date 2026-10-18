+++
key = "modes-in-a-mapping"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)[\x22\x27\x60]?(in\s+)?normal(\s+mode)?[\x22\x27\x60]?'
match = "regex"
hint = "the action is a key that changes mode. Which mode does it take you to?"
+++
# Modes in a mapping

## Concept

The first input of `vim.keymap.set` picks the **mode** the mapping works in:

- `"n"`: Normal mode, where keys move and change text;
- `"i"`: Insert mode, where keys type text.

A mapping only works in its own mode. A Normal-mode mapping does nothing while you're typing, and an Insert-mode one does nothing in Normal mode.

To cover both, give a list of modes. A table can also hold a plain list, with no names, in curly brackets: `{ "n", "i" }`.

```lua
vim.keymap.set({ "n", "i" }, "<F1>", "<Esc>")
```

The action can be a special key, written in angle brackets: `<Esc>` is the Escape key.

## Example

With `vim.keymap.set("n", "U", "i")`, pressing `U` in Normal mode does what `i` does: you're now in **Insert** mode. Typing `U` while already in Insert mode just types a `U`.

## Try it

A config has:

```lua
vim.keymap.set("i", "jj", "<Esc>")
```

You're in Insert mode and type `j` then `j`. Which mode are you in now? Type the mode's name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

The mapping works in Insert mode, and its action is a key. What does that key do there?

## Check

The answer must be Normal (any capitals; "Normal mode" passes too). Insert fails.
