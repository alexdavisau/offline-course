+++
key = "filter-lines"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Guests\nanna\nben\nkai\nmia\nzoe\n"
+++
# Lines through a command: :!

## Concept

Your computer has small command-line programs that each do one job to text: `sort` sorts lines, `uniq` drops a line that repeats the one above it, `tr` swaps characters. A **filter** sends lines from the file through one of them and puts its output back in their place.

Write `!` and the command after a range:

```
:2,$!sort -u
```

That sends lines 2 to the last through `sort -u` (sort, keeping one of each repeated line), and replaces them with the result. Lines outside the range don't move.

In Normal mode, `!` is an operator: `!ip` then a command filters the paragraph, and `!!` filters the cursor's line. Vim fills in the range and the `:` for you, so you type only the command and `Enter`.

`:sort` from **Sorting lines: :sort** is built into Vim; a filter can use any program on the computer. `u` undoes a filter like any other change.

## Example

A file with the lines `pear`, `apple`, `pear`:

| You type | The file afterwards |
|---|---|
| `:%!sort` | `apple`, `pear`, `pear` |
| `u`, then `:%!sort -u` | `apple`, `pear` |
| `u`, then `:%!tr a-z A-Z` | `PEAR`, `APPLE`, `PEAR` |

## Try it

The guest list in `practice.txt` has people on it twice. Below the `Guests` heading, sort the names and keep one of each, through `sort -u`, so the file reads:

```
Guests
anna
ben
kai
mia
zoe
```

The heading stays on line 1. Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

The names are lines 2 to the last: `2,$`. Leave the range out and the heading gets sorted in with them.

## Check

`practice.txt` must be the six lines above (spaces at the end of a line are ignored). The check sees only the saved file, so `:2,$sort u`, built into Vim, also passes.
