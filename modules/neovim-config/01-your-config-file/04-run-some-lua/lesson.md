+++
key = "run-some-lua"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --clean -l \"$LESSON_DIR/check.lua\""]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Running some Lua

## Concept

`print(…)` shows a value: `print(12)` shows `12`, and `print("hi")` shows `hi`.

`..` (two dots) **joins** text into one longer piece of text. A number joined to text becomes text too:

```lua
local pets = 3
print("I have " .. pets .. " pets")
```

shows `I have 3 pets`. The spaces must be inside the quotes: `..` adds nothing between the pieces.

Here Neovim itself runs the Lua file, with no editor window, and **Run** shows what it prints.

## Example

```lua
local days = 7
print("A week has " .. days .. " days")
```

Output:

```
A week has 7 days
```

Copy it into `main.lua` and press **Run** to see it for yourself.

## Try it

`main.lua` starts with `local width = 4`. Below it, make the file print exactly:

```
Tabs are 4 columns wide
```

Use `width` for the number rather than typing `4` into the text, so the sentence stays right if `width` changes. Press **Run** to see the output, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Join three pieces: the text before the number (ending in a space), `width`, and the text after it (starting with a space).

## Check

Running `main.lua` must print the line `Tabs are 4 columns wide`. Then a copy with `width = 6` must print `Tabs are 6 columns wide`, so a typed-in 4 fails. `print("Tabs are", width, "columns wide")` also passes, since Neovim's `print` puts a space between its inputs.
