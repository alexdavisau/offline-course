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
# Setting up a plugin

## Concept

Many plugins change nothing until you call their **setup** function, with a table of your choices:

```lua
require("clock").setup({ format = "24h", seconds = true })
```

Read it in three steps. `require("clock")` loads the plugin's Lua code and gives you its table. `.setup` is a function inside that table. `( … )` calls it, with one input: the table of choices, separated by commas.

A choice you leave out keeps the plugin's default. Choice names are spelt exactly as the plugin gives them, in the same capitals.

## Example

This course's plugin `greet` has two choices: `greeting` (its default is `"Hello"`) and `name` (its default is `"friend"`). Its command `:Greet` says the greeting.

```lua
require("greet").setup({ greeting = "Howdy" })
```

After `:wq` and **Reopen**, `:Greet` shows `Howdy, friend!` at the bottom.

## Try it

`greet` is already installed as a package that loads at start, in `data/nvim/site/pack/course/start/greet/`. In `config/nvim/init.lua`, on the empty line under the comment, call greet's setup with `greeting` set to `"Hi"` and `name` set to your own name (text, so in quotes).

Save and quit with `:wq`, then press **Reopen**, and type `:Greet` and `Enter`: it says hi to you by name. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Both choices go inside the same `{ }`, separated by a comma.

## Check

After start-up, greet must have been set up (`did_setup`), with `greeting` exactly `"Hi"` and `name` set to some text other than the default `"friend"` (and not empty). `:Greet` must then set the greeting it says. `setup("Sam")` (greet's own error), `setup` without brackets, and `Greeting` with a capital each fail with their own message.
