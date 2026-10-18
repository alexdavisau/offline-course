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
# Printing and joining text

## Concept

`print(…)` shows a value. What goes between the brackets is the value to show: `print(30)` shows `30`, and `print("hello")` shows `hello`.

`..` (two dots) joins text into one longer piece of text:

```lua
print("tea" .. "pot")
```

shows `teapot`. A number joined to text becomes text, so `"Room " .. 12` is `Room 12`. Spaces count only when they're inside the quotes: `"Room" .. 12` is `Room12`.

A name works anywhere its value would: if `speed` holds 30, `"Speed " .. speed` is `Speed 30`.

## Example

```lua
local pets = 3
print("I have " .. pets .. " pets")
```

Output:

```
I have 3 pets
```

Copy it into `main.lua` and press **Run** to see it for yourself.

## Try it

`main.lua` starts with `local width = 4`. Below it, make the file print exactly this line, using `width`:

```
Tabs are 4 columns wide
```

Join `width` into the sentence with `..`: don't type the 4 in yourself. Press **Run** to see what it prints, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Look at the spaces: each piece of text needs a space at the end that touches `width`.

## Check

`main.lua` must print the line `Tabs are 4 columns wide`. The check also runs a copy with `width = 6`, which must print `Tabs are 6 columns wide`, so a typed-in 4 fails. `print("Tabs are", width, "columns wide")` passes too: Neovim's `print` puts spaces between its inputs.
