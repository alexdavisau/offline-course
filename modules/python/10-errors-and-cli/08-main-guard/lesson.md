+++
key = "main-guard"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Run it, or use it: if __name__ == "__main__"

## Concept

A Python file can be **run** (`python3 main.py`, or `py main.py` on Windows) or **imported** by another file that wants its functions. Importing runs the whole file, so any `print` or `parse_args` at the top level runs too, which the importing file didn't ask for. Tests, in a later chapter, import files this way.

Python sets the name `__name__` to tell the two apart: it's `"__main__"` when the file is run, and the module's own name when it's imported. So the usual shape is:

```python
def main():
    ...  # what the program does when it's run

if __name__ == "__main__":
    main()
```

Run, it calls `main()`. Imported, it only defines the functions. Each is two underscores either side.

## Example

```python
def shout(word):
    return word.upper() + "!"

def main():
    print(shout("ready"))

if __name__ == "__main__":
    main()
```

Run, it prints `READY!`. Imported by another file, it prints nothing, and that file can call `shout` itself.

## Try it

`main.py` defines `share(to_pay, people)`, then prints two results at the top level. Change it so that:

1. the two prints move into a function called `main` (taking no parameters);
2. `main()` is called only under `if __name__ == "__main__":`.

**Run** prints the same two lines as before. Importing `main.py` must print nothing. Keep `share` as it is. Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Indent the two prints under `def main():`, then put the `if __name__ == "__main__":` line at the very end, at the left edge, with `main()` indented under it.

## Check

The check imports `main.py` (it must print nothing, and `share` must still give back the right shares), then runs it (it must print the same two lines as the starter). `main` must be a function with no parameters, called under `if __name__ == "__main__":`.
