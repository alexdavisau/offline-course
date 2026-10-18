+++
key = "print"
work_area = "editor"
editable = ["main.lua"]
project = true

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --clean -l \"$LESSON_DIR/check.lua\""]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Print a sentence

## Concept

`print(…)` shows a value, and `..` joins text.

## Example

`print("Hello, " .. name)` shows `Hello, Ana` when `name` is `"Ana"`. Press **Run** to see it.

## Try it

Make `main.lua` print `Tabs are 4 columns wide`, using `width`. Press **Run**, then **Check**. Press **Reset** to start over.

## Check

The printed line is right, and still right when `width` changes.
