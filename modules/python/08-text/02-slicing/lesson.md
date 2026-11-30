+++
key = "slicing"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Slicing text in Python

## Concept

Slices are most useful on text with a fixed layout, where each part always sits at the same positions: a date written `2026-03-16`, a product code, a postcode. The slice `[a:b]` lifts out one part, and it works whatever the actual characters are, as long as the layout holds.

Work out the positions once, by counting from 0, and write them as slices. For the end of the text, a negative start such as `[-2:]` is safer than counting, because it stays right if the front part grows.

A slice is new text: the original isn't changed.

## Example

```python
date = "2026-03-16"
year = date[:4]
month = date[5:7]
day = date[-2:]
print(day, month, year)
```

Output:

```
16 03 2026
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `code`, a booking code laid out as three letters, a dash, a four-digit year, a dash and a four-digit number: `SYD-2026-0042`. Below it, make each part with a slice:

1. `place`: the three letters;
2. `year`: the four-digit year;
3. `number`: the last four digits.

All three stay as text. Press **Run**, then **Check**. The check also tries other codes with the same layout. Press **Reset** to go back to the starting file.

## Hint

Count the positions: `S` is 0 and the first dash is 3, so the year starts at 4.

## Check

The check runs `main.py` with other codes in place of `code` (`MEL-2031-1187` and `PER-1999-0005` among them), and `place`, `year` and `number` must be those parts, as text (`str`). The file must use slices; `code.split("-")` gives the same parts but fails with a nudge to slice. No message shows a right value.
