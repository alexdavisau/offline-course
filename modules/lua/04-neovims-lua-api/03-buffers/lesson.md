+++
key = "buffers"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Buffers through vim.api

## Concept

`vim.api` holds Neovim's own functions, all named `nvim_…`. Plugins use them, and so can programs outside Neovim.

Many work on a **buffer**: the text of a file open in Neovim. Buffer number `0` means the current one. Under `nvim -l` it's a new, empty buffer with one empty line.

Lines here are counted from **0**, and a range stops just before its end:

```lua
vim.api.nvim_buf_get_lines(0, 0, 2, false)
```

gives the first two lines, as a list. `-1` as the end means "to the last line".

- `nvim_buf_set_lines(0, first, stop, false, list)` replaces that range with the lines in `list`;
- `nvim_buf_line_count(0)` gives how many lines there are.

The `false` asks Neovim not to complain about a range past the end.

## Example

```lua
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "red", "blue" })
vim.api.nvim_buf_set_lines(0, 0, 1, false, { "pink" })
local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
print(lines[1] .. " " .. lines[2])
```

Output:

```
pink blue
```

## Try it

In `main.lua`:

1. replace everything in the current buffer with three lines: `# settings`, `tabstop = 8` and `number = true`;
2. then replace **only** the second line with `tabstop = 4`;
3. print the buffer's line count, then its second line.

**Run** should print:

```
3
tabstop = 4
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The second line is line 1 when counting from 0, and its range stops before line 2.

## Check

After `main.lua` runs, the current buffer must hold exactly `# settings`, `tabstop = 4` and `number = true`, and the file must print `3` then `tabstop = 4`.
