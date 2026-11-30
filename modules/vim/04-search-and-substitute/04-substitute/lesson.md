+++
key = "substitute"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "name; age; town\nKai, 34, Bega, NSW\nLena; 29; Orange\n"
+++
# Replacing text with :s

## Concept

`:s` (for *substitute*) finds a pattern on the cursor's line and replaces it:

```
:s/old/new/
```

Type it in Normal mode and press `Enter`. The pattern between the first two slashes works like a `/` search, and the text between the last two is what goes in its place.

On its own, `:s` replaces only the **first** match on the line. Add the `g` flag (for *global*) at the end to replace every match on the line:

```
:s/old/new/g
```

Only the cursor's line changes; every other line stays as it is. `u` undoes the whole substitution in one go.

## Example

The line `one fish two fish`, with the cursor anywhere on it:

| You type | The line afterwards |
|---|---|
| `:s/fish/cat/` then `Enter` | `one cat two fish` |
| `u`, then `:s/fish/cat/g` then `Enter` | `one cat two cat` |

## Try it

Line 2 of `practice.txt` uses semicolons where it should use commas. Move to line 2 and replace **every** `;` on it with `,`, so the file reads:

```
name; age; town
Kai, 34, Bega, NSW
Lena; 29; Orange
```

The other two lines keep their semicolons. Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`j` first, so the cursor is on line 2. Without the `g` at the end, only the first `;` changes.

## Check

`practice.txt` must be the three lines above (spaces at the end of a line are ignored). The check sees only the saved file, so `f;` with `r,` and `;` also passes: `:s` does the whole line at once.
