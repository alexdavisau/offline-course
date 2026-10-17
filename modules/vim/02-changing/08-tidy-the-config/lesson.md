+++
key = "tidy-the-config"
work_area = "neovim"
editable = ["practice.txt"]
project = true
builds_on = ["modes", "save-and-quit", "hjkl", "line-ends", "find", "word-objects", "change", "quotes-and-brackets", "repeat", "replace"]

[check]
type = "criteria"

[[check.items]]
name = "quoted values changed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" quotes"]

[[check.items]]
name = "version number overwritten"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" version"]

[[check.items]]
name = "doubled word removed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" doubled"]

[[check.items]]
name = "brackets sorted out"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" brackets"]

[[check.items]]
name = "every on switched to off"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" off"]

[[check.items]]
name = "typos fixed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" typos"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "practice.txt"
expected = """
# photo app settings
name = "Holiday snaps"
owner = "sam"
version = 1.0.0
theme = "dark"
size = [1280, 720]
tags = []
timeout = 30
upload = off
sync = off
backup = off
cache = off
retries = 3
"""
+++
# Project: tidy the config

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use what this chapter taught, all together, to tidy up a settings file.

`practice.txt` is the settings file for a photo app, and it's a mess: placeholder values in quotes, an old version number, a doubled word, the wrong brackets, settings switched on that should be off, and two typos. Each kind of fix has a quick tool from this chapter. Picking the right one is the skill you're practising.

## Example

A smaller settings file, with the cursor on line 1:

```
user = "guest"
point = (1, 2)
wifi = on
sound = on
```

| You press | What happens |
|---|---|
| `f"` `ci"`, type `kim`, `Esc` | `user = "kim"` |
| `j` `f(` `ca(`, type `[3, 4]`, `Esc` | `point = [3, 4]` |
| `j` `$` `ciw`, type `off`, `Esc` | `wifi = off` |
| `j` `.` | `sound = off` |

The file afterwards:

```
user = "kim"
point = [3, 4]
wifi = off
sound = off
```

There's more than one way to make each fix. Any keys are fine, as long as the file ends up right.

## Try it

Tidy `practice.txt` so that it reads exactly this:

```
# photo app settings
name = "Holiday snaps"
owner = "sam"
version = 1.0.0
theme = "dark"
size = [1280, 720]
tags = []
timeout = 30
upload = off
sync = off
backup = off
cache = off
retries = 3
```

That means:

- change the text in quotes for `name` and `owner`;
- overwrite the version number;
- delete one `dark` from the theme;
- swap the round brackets of `size` for square ones with the new numbers, empty the `tags` list, and delete the note in brackets after `timeout`;
- switch `upload`, `sync` and `backup` from `on` to `off`;
- fix the spellings of `cache` and `retries`.

Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

Change the first `on` to `off`, then let `.` do the other two. If something goes wrong, `u` takes it back.

## Check

Seven named goals, each checked on its own:

- **quoted values changed:** lines reading exactly `name = "Holiday snaps"` and `owner = "sam"`.
- **version number overwritten:** a line reading exactly `version = 1.0.0`.
- **doubled word removed:** a line reading exactly `theme = "dark"`.
- **brackets sorted out:** lines reading exactly `size = [1280, 720]`, `tags = []` and `timeout = 30`.
- **every on switched to off:** lines reading exactly `upload = off`, `sync = off` and `backup = off`.
- **typos fixed:** lines reading exactly `cache = off` and `retries = 3`.
- **file matches the target exactly:** `practice.txt` is the thirteen lines above.

Spaces at the end of a line are ignored throughout.

It draws on: What a mode is; Typing, saving and quitting; Moving with h, j, k and l; Jumping along a line; Finding a character on a line; Inner and around a word; Changing text with c; Quotes and brackets; Repeating a change with .; and Replacing characters with r and R.
