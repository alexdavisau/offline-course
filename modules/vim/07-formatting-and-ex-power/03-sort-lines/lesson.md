+++
key = "sort-lines"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "apples\nbananas\ncherries\nfigs\nkiwi\npears\n"
+++
# Sorting lines: :sort

## Concept

`:sort` puts lines in order. On its own it sorts every line of the file; with a range in front, only those lines:

| You type | What it does |
|---|---|
| `:sort` | sorts the whole file, A to Z |
| `:sort!` | sorts it backwards, Z to A |
| `:sort u` | sorts it and removes repeated lines (*unique*) |
| `:sort n` | sorts by the number on each line, so 9 comes before 10 |
| `:'<,'>sort` | sorts only the lines selected with `V` |

Without `n`, lines are compared character by character, so `10` comes before `9`, the way `1` comes before `9`. Capital letters come before small ones.

## Example

The lines `10 pens`, `9 cups` and `100 bags`:

| You type | The order afterwards |
|---|---|
| `:sort` | `10 pens`, `100 bags`, `9 cups` |
| `:sort n` | `9 cups`, `10 pens`, `100 bags` |

## Try it

Sort the fruit in `practice.txt` into A to Z order, so the file reads:

```
apples
bananas
cherries
figs
kiwi
pears
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

One command, no range: the whole file is the list.

## Check

`practice.txt` must be the six lines above (spaces at the end of a line are ignored). The check sees only the saved file, so moving lines with `dd` and `p` also passes.
