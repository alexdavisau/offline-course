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
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Setting a plugin up

## Concept

Many plugins do nothing much until you call their `setup` function, handing it a table of **choices**:

```lua
require("clock").setup({ hours = 24, seconds = false })
```

Read it in three steps: `require("clock")` loads the plugin's Lua code (its `lua/clock/init.lua`); `.setup` is the function called `setup` inside it; and `( … )` calls it, with one input, a table. Each `name = value` in the table is one choice. Any choice you leave out keeps the plugin's own default.

The brackets matter: `.setup` without `( … )` names the function but never calls it. And choice names are spelt exactly as the plugin spells them, capitals included.

## Example

With `require("clock").setup({ hours = 12 })`, the clock plugin shows 12-hour times, and keeps its default for `seconds`.

## Try it

This lesson ships a small plugin, `greet`, written for this course, in `data/nvim/site/pack/course/start/greet/`. Its choices are `greeting` (default `"Hello"`) and `name` (default `"friend"`), and `:Greet` says the greeting.

In the Neovim panel's `config/nvim/init.lua`, call greet's setup on the empty line, with `greeting` set to `"Hi"` and `name` set to your own name. Save and quit with `:wq`, press **Reopen**, and type `:Greet` to see it. Then press **Check**. Press **Reset** to start again.

## Hint

The choices go inside a table, in curly brackets, inside the round brackets of the call.

## Check

The config must start without an error, greet's `setup` must have run, its `greeting` must be `"Hi"`, its `name` must be text that isn't empty or `"friend"`, and `:Greet` must say the greeting. `setup("Sam")` fails with greet's own error; `.setup` without `( … )` and `Greeting` with a capital each fail too.
