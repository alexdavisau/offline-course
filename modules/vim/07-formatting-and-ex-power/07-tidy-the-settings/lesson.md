+++
key = "tidy-the-settings"
work_area = "neovim"
editable = ["settings.conf", "extra.conf"]
project = true
builds_on = ["save-and-quit", "ranges", "global", "shift-lines", "sort-lines", "read-a-file", "filter-lines", "ex-or-normal"]

[check]
type = "criteria"

[[check.items]]
name = "comments deleted"
[check.items.check]
type = "python"
script = "check.py"
args = ["comments"]

[[check.items]]
name = "extra settings read in"
[check.items.check]
type = "python"
script = "check.py"
args = ["extra"]

[[check.items]]
name = "sorted, one of each"
[check.items.check]
type = "python"
script = "check.py"
args = ["sorted"]

[[check.items]]
name = "indented two spaces"
[check.items.check]
type = "python"
script = "check.py"
args = ["indented"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "settings.conf"
expected = """
[app]
  autosave = on
  height = 480
  language = en
  sounds = off
  theme = dark
  width = 640
  zoom = 2
"""
+++
# Project: tidy the settings

## Concept

This is the chapter's project. There's no new idea in it: you'll tidy a whole file with a handful of Ex commands, none of them needing the cursor on a particular line.

`settings.conf` holds a photo app's settings under an `[app]` heading. It has old comments in it, one setting twice, no order and no indenting, and two settings live in a separate file, `extra.conf`, that belong in it.

## Example

The same steps on a smaller file, `a.conf`, which reads `[x]`, `# old`, `b = 2`, `a = 1`:

| You type | `a.conf` afterwards |
|---|---|
| `:g/^#/d` | `[x]`, `b = 2`, `a = 1` |
| `:2,$sort` | `[x]`, `a = 1`, `b = 2` |
| `:set shiftwidth=2 expandtab`, then `:2,$normal >>` | `[x]`, `  a = 1`, `  b = 2` |

## Try it

Tidy `settings.conf` so that it reads:

```
[app]
  autosave = on
  height = 480
  language = en
  sounds = off
  theme = dark
  width = 640
  zoom = 2
```

That means:

- delete the comment lines (those starting with `#`);
- read `extra.conf` in, so its two settings join the others;
- sort the settings below `[app]` into A to Z order, keeping one of each;
- indent every setting by two spaces, and leave `[app]` where it is.

Leave `extra.conf` as it is. Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

Do the sort after the read, so the new settings are sorted in too, and keep `[app]` out of every range with `2,$`. `:2,$!sort -u` and `:2,$sort u` both sort and drop the repeat.

## Check

Five named goals, each checked on its own; each also needs `[app]` still on line 1:

- **comments deleted:** no line starting with `#`.
- **extra settings read in:** `language = en` and `sounds = off` are in the file.
- **sorted, one of each:** the settings below `[app]` are in A to Z order, with no setting twice.
- **indented two spaces:** every line below `[app]` starts with exactly two spaces, and no Tab.
- **file matches the target exactly:** `settings.conf` is the eight lines above.

Spaces at the end of a line are ignored throughout. The check sees only the saved file, so any keys that get it there pass.

It draws on: Typing, saving and quitting; Choosing the lines: ranges; Every matching line: :g; Indenting lines: > and <; Sorting lines: :sort; Pulling in another file: :r; Lines through a command: :!; and Ex commands and Normal keys together.
