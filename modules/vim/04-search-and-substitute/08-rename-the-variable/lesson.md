+++
key = "rename-the-variable"
work_area = "neovim"
editable = ["report.py"]
project = true
builds_on = ["save-and-quit", "undo-redo", "search", "star", "what-is-a-pattern", "substitute", "substitute-all", "ranges", "global"]

[check]
type = "criteria"

[[check.items]]
name = "tmp renamed to total"
[check.items.check]
type = "python"
script = "check.py"
args = ["renamed"]

[[check.items]]
name = "tmpl left alone"
[check.items.check]
type = "python"
script = "check.py"
args = ["tmpl"]

[[check.items]]
name = "comment lines stripped"
[check.items.check]
type = "python"
script = "check.py"
args = ["comments"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "report.py"
expected = """
sales = [12, 30, 8, 15]
total = 0
for s in sales:
    total = total + s
tmpl = "Total: {}"
print(tmpl.format(total))
average = total / len(sales)
"""
+++
# Project: rename the variable

## Concept

This is the chapter's project. There's no new idea in it: you'll search, substitute and delete by pattern, all together.

`report.py` is a short Python script (you don't need to know Python: it's just text here). Whoever wrote it called the running total `tmp`, which says nothing, and left notes everywhere. You'll give the name a proper one throughout, without breaking a different name that happens to start the same way, and strip the notes out.

## Example

A smaller file, with one name to change and one note:

```
# count the cups
n = 0
n = n + 1
name = "cups"
```

| You type | What happens |
|---|---|
| `:%s/\<n\>/cups/g` | the three whole-word `n`s become `cups`; `name` is safe |
| `:g/^#/d` | the note goes |

The file afterwards:

```
cups = 0
cups = cups + 1
name = "cups"
```

## Try it

Tidy `report.py` so that it reads exactly this:

```
sales = [12, 30, 8, 15]
total = 0
for s in sales:
    total = total + s
tmpl = "Total: {}"
print(tmpl.format(total))
average = total / len(sales)
```

That means:

- rename every `tmp` to `total`, but leave `tmpl` as it is;
- delete every comment line: each line whose first character, after any spaces, is `#`. One of them is indented.

Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

`*` on a `tmp` shows which ones are whole words. For the comments, `\s*` matches any spaces before the `#`.

## Check

Four named goals, each checked on its own:

- **tmp renamed to total:** no whole-word `tmp` left outside the comments, and the four lines that used it read as above.
- **tmpl left alone:** `tmpl = "Total: {}"` is unchanged, and `tmpl` didn't turn into something else (a substitution without `\<` and `\>` makes it `totall`).
- **comment lines stripped:** no line whose first non-space character is `#`, and the code lines kept.
- **file matches the target exactly:** `report.py` is the seven lines above.

Spaces at the end of a line are ignored throughout. The check sees only the saved file, so any keys that get it there pass: `*`, `ciw`, `n` and `.` for the rename, or `/` and `dd` for the comments.

It draws on: Typing, saving and quitting; Undo and redo; Searching with / and ?; Searching for the word under the cursor: * and #; Patterns in Vim; Replacing text with :s; Replacing through the whole file: :%s; Choosing the lines: ranges; and Every matching line: :g.
