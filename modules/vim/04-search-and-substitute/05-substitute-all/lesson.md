+++
key = "substitute-all"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Bookings 2026\n2026-01-12 pool\n2026-02-03 sauna, moved to 2026-02-10\n2026-03-21 pool\nTerms: all of 2026, until 30 June 2026\n"
+++
# Replacing through the whole file: :%s

## Concept

Put `%` between the `:` and the `s`, and the substitution runs on **every line** of the file:

```
:%s/old/new/g
```

`%` means "all lines". The `g` still means "every match on each line": without it, only the first match on each line changes, and a line that holds the pattern twice keeps its second one.

Add `c` (for *confirm*) to the flags, as `:%s/old/new/gc`, and Vim stops at each match and asks `replace with new (y/n/a/q/l/^E/^Y)?`. Press `y` to replace that one, `n` to skip it, `a` to replace all the rest, or `q` to stop. Use it when only some of the matches should change.

The bottom line says how many substitutions were made, such as `6 substitutions on 4 lines`.

## Example

A shopping list where `apple` appears five times, twice on one line:

| You type | What changes |
|---|---|
| `:%s/apple/pear/` | the first `apple` on each line: one is left |
| `u`, then `:%s/apple/pear/g` | all five |
| `u`, then `:%s/apple/pear/gc` | each one you answer `y` to |

## Try it

The bookings in `practice.txt` were copied from last year. Change every `2025` in the file to `2026`, with one `:%s`. Some lines have it twice.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Check the bottom line after `Enter`: there are seven to change, on five lines. If a line still says 2025, the `g` is missing.

## Check

`practice.txt` must be the bookings with every `2025` changed to `2026` and nothing else changed (spaces at the end of a line are ignored). The check sees only the saved file, so `:%s/2025/2026/gc` with `a`, or several `:s` commands, also pass.
