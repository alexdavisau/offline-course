+++
key = "yank-and-put"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "09:00 maths\n10:00 break\n11:00 english\n12:00 break\n"
+++
# Copying with y, pasting with p

## Concept

`y` (for *yank*) is an operator, like `d` and `c`. It copies what a motion or text object covers into the register, and changes nothing: `yiw` copies the word under the cursor, and `y$` copies to the end of the line.

Pressed twice, it works on the whole line, like `dd`: `yy` copies the line the cursor is on.

`p` puts the register's text back:

- a copied **line** goes in as a new line **below** the cursor's line;
- copied **words or characters** go in just **after** the cursor, inside the line.

So `yyp` duplicates a line, and `yiw`, a move, then `p` copies a word somewhere else.

## Example

A file with two lines, and the cursor on line 1:

```
north road
south road
```

| You press | What happens |
|---|---|
| `yy` | `north road` is copied; nothing changes |
| `j` then `p` | a copy goes in below `south road` |

The file afterwards:

```
north road
south road
north road
```

## Try it

`practice.txt` is a school timetable. Lunch at 12:00 looks just like the break. Copy the `10:00 break` line, put the copy below `11:00 english`, then change its `10` to `12`, so the file reads:

```
09:00 maths
10:00 break
11:00 english
12:00 break
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`yy` on the break line, `j` down to english, then `p`. The copy's `10` can be fixed with `r` (from **Replacing characters with r and R**) or `cw`.

## Check

`practice.txt` must be the four lines above (spaces at the end of a line are ignored). The check sees only the saved file, so retyping the line passes too: `yy` and `p` are there to save you the work.
