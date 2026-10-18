+++
key = "plug"
work_area = "neovim"
nvim_config = "lesson"
editable = [
  "config/nvim/init.lua",
  "data/nvim/site/pack/course/opt/greet/lua/greet/init.lua",
  "data/nvim/site/pack/course/opt/greet/plugin/greet.lua",
]

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Load a plugin with packadd

## Concept

A plugin in `pack/<group>/opt/` waits for `:packadd <name>`.

## Example

`vim.cmd.packadd("ruler")` loads a plugin called ruler.

## Try it

Make the setup line work by loading greet first. Save with `:wq`, then press **Reopen**. Press **Reset** to start over.

## Check

No start-up error; greet is loaded and set up.
