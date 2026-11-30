+++
key = "pathlib"
work_area = "editor"
editable = ["main.py", "orders.csv"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Paths as objects: pathlib

## Concept

The `pathlib` module turns a path into a **Path object**, which knows how to take itself apart. `import pathlib`, then `p = pathlib.Path("reports/june.txt")`:

- `p.name` is the last part, `june.txt`; `p.stem` is that without its ending, `june`; and `p.suffix` is the ending, `.txt`.
- `p.with_suffix(".csv")` gives a new Path with a different ending.
- `p.exists()` is `True` if there's a file or folder there.
- `p.read_text(encoding="utf-8")` reads the whole file in one step, opening and closing it for you.

`str(p)` turns a Path back into text. Path objects use the right separator on every system, so the same code works on Windows, macOS and Linux.

## Example

```python
import pathlib

p = pathlib.Path("photos/beach.jpeg")
print(p.stem, p.suffix)
print(p.with_suffix(".png").name)
print(p.exists())
```

Output (in a folder with no `photos` folder):

```
beach .jpeg
beach.png
False
```

## Try it

`main.py` starts with `filename = "orders.csv"`, a file that's in your lesson folder. Below it, make a Path from `filename`, then make:

1. `found`: `True` if the file exists, `False` if it doesn't;
2. `report_name`: the file's name without its ending, then `-report.txt`, as text. For `orders.csv` that's `orders-report.txt`;
3. `kind`: the file's ending, such as `.csv`, as text.

Press **Run**, then **Check**. The check also tries other names, including a file that isn't there and one inside a folder. Press **Reset** to go back to the starting files.

## Hint

`report_name` is the stem with some text added: `p.stem + "-report.txt"`.

## Check

The check runs `main.py` with other names in place of `filename` (a file that exists in another folder, a `.json` name that doesn't exist, and a name with two dots), and `found` must be `True` or `False` to match, `report_name` the stem plus `-report.txt` (no folders in it), and `kind` the ending, both as text. No message shows a right value.
