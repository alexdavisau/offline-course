+++
key = "setup"
work_area = "neovim"
editable = [
  "config/nvim/init.lua",
  "data/nvim/site/pack/course/start/greet/lua/greet/init.lua",
  "data/nvim/site/pack/course/start/greet/plugin/greet.lua",
]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Setting a plugin up

## Concept

Many plugins load at start but wait for you to **set them up**: to call their `setup` function with your choices.

`require("name")` gives back the plugin's own table, and `setup` is a function inside it. So the call is:

```lua
require("clock").setup({ hours = 24, seconds = false })
```

Its one input is a table of choices: named values, with commas between them. Each plugin's help lists the names it understands, and a choice you leave out keeps the plugin's default.

It must be a table, in curly brackets. A plugin can't tell what a bare value such as `"24"` is meant to be, and usually stops with an error.

## Example

```lua
require("greet").setup({ name = "Ana" })
```

After `:wq` and **Reopen**, `:Greet` shows `Hello, Ana!` at the bottom: Ana's name, with greet's default greeting.

## Try it

This lesson comes with `greet`, a tiny plugin written for this course, already in `data/nvim/site/pack/course/start/greet/`. It loads at start, and makes the command `:Greet`.

In `config/nvim/init.lua`, call greet's `setup` with two choices: `greeting` set to `"Hi"`, and `name` set to your own name. Press `i` on the empty line under the comment, type the line, then `Esc`. Save and quit with `:wq`, then press **Reopen**.

Try it out: type `:Greet` and Enter. The bottom line says hello to you. Then press **Check**. Press **Reset** to start again.

## Hint

If Neovim stops with `greet.setup needs a table`, put your choices inside curly brackets, each one as `name = value`.

## Check

`require("greet").did_setup` must be true, with `greeting` exactly `"Hi"` and `name` some text that isn't empty and isn't greet's default, `"friend"`; `:Greet` must then work. A capital `Greeting` and a `setup` that's never called get their own messages.
