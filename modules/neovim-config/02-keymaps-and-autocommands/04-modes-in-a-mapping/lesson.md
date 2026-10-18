+++
key = "modes-in-a-mapping"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((you[’']?re|it[’']?s|you are|it is|i[’']?m|i am|now)\s+)?(back\s+)?(in\s+)?normal(\s+mode)?(\s+(again|now))?'''
match = "regex"
hint = "the action runs as if you'd pressed those keys yourself."
+++
# Modes in a mapping

## Concept

A mapping's first input picks the mode it works in:

- `"n"`: Normal mode;
- `"i"`: Insert mode, while you type;
- `{ "n", "i" }`: both. Curly brackets with plain values inside make a **list**, a table without names.

A mapping only fires in its own mode. A Normal-mode mapping does nothing while you're typing in Insert mode, and the other way round.

The action runs as if you'd pressed its keys yourself, **in that mode**. So in an Insert-mode mapping, plain letters in the action are typed into the text, and a key with a name, such as `<Esc>`, is pressed.

```lua
vim.keymap.set({ "n", "i" }, "<F8>", "<cmd>write<cr>")
```

F8 saves, whether you're typing or not.

## Example

```lua
vim.keymap.set("n", "<F2>", "i")
```

You're in Normal mode and press F2. The action presses `i`, so you're now in **Insert** mode, ready to type.

## Try it

A config has this mapping:

```lua
vim.keymap.set("i", "<F2>", "<Esc>")
```

You're in Insert mode, typing, and you press F2. Which mode are you in now? Type the mode's name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be Normal (any capitals; "normal mode", "you're in Normal mode" and "back in Normal mode" also pass).
