+++
key = "run-some-lua"
work_area = "editor"
needs_setup = "get-set-up"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Running some Lua

## Concept

Before putting Lua in a config, it helps to run a little on its own. Neovim can run a Lua file for you, and **Run** does exactly that.

`print(…)` shows a value. Put the value in the brackets:

```lua
local city = "Perth"
print(city)
```

shows `Perth`.

`..` (two dots) **joins** text into one longer piece of text. A number joins in too, and becomes text:

```lua
print("I live in " .. city)
print(2 .. " dogs")
```

shows `I live in Perth` and `2 dogs`. `..` adds no spaces of its own, so put the spaces inside the quotes.

`print` can also take several values with commas between them, `print("I live in", city)`, and puts one space between each.

## Example

```lua
local cats = 3
print("We have " .. cats .. " cats")
```

Output:

```
We have 3 cats
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` starts with `local width = 4`. Below it, make the file print exactly this line:

```
Tabs are 4 columns wide
```

Use `width` for the number: don't type the `4` into the text. If `width` changed to 6, the line should change too.

Press **Run** to see what it prints, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Look at the spaces: the text before `width` needs a space at its end, and the text after it needs one at its start.

## Check

`main.lua` must print `Tabs are 4 columns wide`. The check also runs a copy with `width = 6`, which must print `Tabs are 6 columns wide`, so a typed-in 4 fails. The `..` form and the comma form both pass.
