+++
key = "vim-fn"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Vimscript functions: vim.fn

## Concept

Vim's own built-in functions, listed in `:help functions`, can be called from Lua through `vim.fn`:

```lua
print(vim.fn.toupper("tea"))
```

shows `TEA`.

`vim.fn.has("…")` asks Neovim whether it has something: `has("nvim-0.11")` for a version, `has("win32")`, `has("mac")` and `has("linux")` for the system it runs on.

These functions come from Vimscript, which answers yes or no with the **numbers** 1 and 0. In Lua, 0 counts as true, so a bare `if vim.fn.has("mac") then` is always true. Compare with 1:

```lua
if vim.fn.has("nvim-0.11") == 1 then
```

## Example

```lua
local loud = vim.fn.toupper("hello")
local recent = vim.fn.has("nvim-0.10") == 1
print(loud .. " " .. tostring(recent))
```

Output, on Neovim 0.10 or later:

```
HELLO true
```

## Try it

In `main.lua`, store a string in `system`:

- `"Windows"` when Neovim has `win32`;
- `"macOS"` when it has `mac`;
- `"Linux or other"` otherwise.

Then print `system`. **Run** prints the system you're on.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** says `Windows` on a computer that isn't, look at what the test compares with.

## Check

`system` must match the system the check runs on, worked out with `vim.fn.has`, and the file must print it. A test without `== 1` gives `Windows` everywhere, which the check catches on macOS and Linux.
