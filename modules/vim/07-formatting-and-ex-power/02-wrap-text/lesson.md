+++
key = "wrap-text"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Welcome to the garden club. We meet on\nthe first Saturday of every month at the\ncommunity hall, and new members are\nalways welcome.\n"
+++
# Wrapping text: gq

## Concept

A long line of prose can be **wrapped**: broken into shorter lines at the spaces between words, so no line is wider than a limit. `gq` is the operator that does it, and `:set textwidth=` sets the limit:

```
:set textwidth=40
```

Then `gqq` wraps the cursor's line, `gq` in Visual mode wraps the selected lines, and `gqip` wraps the whole paragraph the cursor is in (`ip`, *inner paragraph*, is the text object for a run of lines between blank lines).

`gq` also works the other way: on several short lines of one paragraph, it joins them up and refills them to the width.

## Example

With `:set textwidth=20`, the line `the quick brown fox jumps over the lazy dog` and `gqq`:

```
the quick brown fox
jumps over the lazy
dog
```

## Try it

`practice.txt` is one long line. Wrap it so that no line is wider than 40 characters, so the file reads:

```
Welcome to the garden club. We meet on
the first Saturday of every month at the
community hall, and new members are
always welcome.
```

Type `:set textwidth=40` first. Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

After the setting, `gqq` on the line does it all. If the lines come out the wrong length, check the number in `:set textwidth?`, which shows the current setting.

## Check

`practice.txt` must be the four lines above (spaces at the end of a line are ignored). The check sees only the saved file, so breaking the line by hand with `r` and `Enter` also passes.
