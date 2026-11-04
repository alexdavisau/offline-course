+++
key = "lazy"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Taking as little as possible

## Concept

To match one quoted value, or one bracketed note, the end of the match must be the **first** closing mark, not the last. There are two ways to say so:

- a lazy repeat: open, `.*?`, close; `.*?` stops at the first closing mark that lets the match finish;
- a negated class: open, `[^…]*` listing the closing mark, close; the class can't step over a closing mark, so the match can't run past one.

Both find the same text here. The negated class is often clearer to read: it says what may come between, and it stays correct if a later part of the pattern changes.

In this lesson the check compares your pattern's **first match** in each line with the text it should be.

## Example

A library's notes put remarks in brackets. Both patterns find `(a)` first in `(a) and (b)`:

```
\(.*?\)
\([^)]*\)
```

The greedy `\(.*\)` would find `(a) and (b)`.

## Try it

Larkspur's depot export writes settings as `name="value"` pairs. For each line, your pattern's first match must be the first quoted value, quotes included:

- `name="Ana" depot="SYD"` gives `"Ana"`
- `name="Kenji" depot="MEL"` gives `"Kenji"`
- `name="Ben Tasker" depot="SYD"` gives `"Ben Tasker"`
- `name="Tom" role="IT lead"` gives `"Tom"`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The value ends at the first `"` after it starts. A value may hold a space, and may even be empty.

## Check

Mode `first`: the first match in each line must be exactly the quoted value. Both `".*?"` and `"[^"]*"` pass. Hidden lines: `name="" depot="BNE"` gives `""`, `id=7 name="Jo" depot="PER"` gives `"Jo"`, `name="Unit 4, Botany" depot="SYD"` gives `"Unit 4, Botany"`, and `name=Ana depot=SYD` must give no match at all.
