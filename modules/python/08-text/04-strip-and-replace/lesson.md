+++
key = "strip-and-replace"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Tidying text: strip and replace

## Concept

Text typed by people, or read from a file, often has stray spaces at the ends, or a newline after it. Two methods tidy it up:

- `.strip()` removes spaces, tabs and newlines from **both ends**. Spaces in the middle stay.
- `.replace(old, new)` swaps **every** copy of `old` for `new`. Replacing with `""` deletes it.

Like every text method, each gives back new text and leaves the original alone. You can chain them, reading left to right: `raw.strip().lower()` strips first, then lowers the capitals.

## Example

```python
raw = "  Blue   Mountains \n"
print("[" + raw.strip() + "]")
print(raw.strip().replace(" ", "_"))
```

Output:

```
[Blue   Mountains]
Blue___Mountains
```

The three spaces in the middle survive `strip`, and each one becomes an underscore. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `raw`, a drink's name as someone typed it, with stray spaces. Below it, make:

1. `name`: `raw` with the spaces at both ends removed, and a capital at the start of each word (`.title()`, from **Methods**): `Flat White`;
2. `slug`: the same name in lower case, with each space replaced by a dash: `flat-white`.

Press **Run**, then **Check**. The check also tries other names, including one with a newline at the end. Press **Reset** to go back to the starting file.

## Hint

Strip first, then change the case, then replace: `raw.strip().lower().replace(...)`.

## Check

The check runs `main.py` with other text in place of `raw` (`"  iced long black\n"`, `"mocha"` and `" chai latte "` among them), and `name` and `slug` must be the tidied text. No message shows a right value.
