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

`vim.fn.has("…")` asks Neovim whether it has something: `has("nvim-0.11")` for a version, `has("wsl")` for Linux running inside Windows, and a name for each system it runs on.

These functions come from Vimscript, which answers yes or no with the **numbers** 1 and 0. In Lua, 0 counts as true, so a bare `if vim.fn.has("wsl") then` is always true. Compare with 1:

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

Copy it into the editor and press **Run** to see it for yourself.

## Try it

In `main.lua`, store a string in `system`:

- `"Windows"` when Neovim has `win32`;
- `"macOS"` when it has `mac`;
- `"Linux or other"` otherwise.

Then print `system`. **Run** prints the system you're on.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Look at what each `has` test compares with: `has` answers with a number, and Lua treats every number as true.

## Check

The check runs `main.lua` three times, with `vim.fn.has` made to answer as Windows, macOS and Linux would. Each time, `system` must name that system, and the file must print it. So the check gives the same result on any computer, and a test without `== 1` is caught wherever you are.
