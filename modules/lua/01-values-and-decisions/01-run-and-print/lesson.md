+++
key = "run-and-print"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Running a Lua file

## Concept

Lua is a small programming language. Neovim has it built in: a Neovim config is a Lua file, and so is a plugin. This course teaches the language first, then the parts of it that belong to Neovim.

You need Neovim 0.10 or later: the **Get set up** chapter of the Neovim config course installs it. Neovim runs your file for you, and **Run** shows what it prints.

A program runs from the top line to the bottom. `print(…)` shows a value on a line of its own. Text goes in double quotes, so Lua can tell where it starts and ends. A number needs none:

```lua
print("Good morning")
print(12)
```

This shows `Good morning`, then `12`.

## Example

```lua
print("Lua is small")
print("It fits inside Neovim")
```

Output:

```
Lua is small
It fits inside Neovim
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` holds one comment line. A line starting with `--` is a **comment**: a note for people, which Lua skips.

Below the comment, make the file print exactly this line:

```
Neovim speaks Lua
```

Press **Run** to see what it prints, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Put the text inside the brackets, in double quotes. Without the quotes, Lua reads the words as names and stops with an error.

## Check

`main.lua` must run without an error and print the line `Neovim speaks Lua`, with the same capitals and spaces (spaces at the ends of the line are ignored). Other lines may be printed too.
