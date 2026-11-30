+++
key = "argparse"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Arguments made easy: argparse

## Concept

Checking `sys.argv` by hand gets long once a program takes options. The `argparse` module does it for you: you describe the arguments, and it reads them, turns them into numbers, writes the usage line and refuses bad input.

```python
parser = argparse.ArgumentParser(description="Convert minutes.")
parser.add_argument("minutes", type=int)
parser.add_argument("--hours", action="store_true")
parser.add_argument("--round", type=int, default=0)
args = parser.parse_args()
```

- A plain name (`"minutes"`) is **positional**: it must be given, in that place.
- A name starting `--` is an **option**: it may be left out, and takes the `default` then. `type=int` turns it into a whole number.
- `args.minutes` and `args.round` hold the values.

Bad input (`main.py abc`) prints the usage and an error to standard error, and exits with code 2. `main.py -h` prints help.

## Example

```python
import argparse

parser = argparse.ArgumentParser()
parser.add_argument("minutes", type=int)
parser.add_argument("--speed", type=int, default=1)
args = parser.parse_args()
print(args.minutes * 60 // args.speed, "seconds")
```

`python3 main.py 3` (`py main.py 3` on Windows) prints `180 seconds`; `python3 main.py 3 --speed 2` prints `90 seconds`. **Run**, with no arguments, shows `error: the following arguments are required: minutes`, with exit code 2.

## Try it

`main.py` sets `to_pay = 5445`, a bill in cents. Use `argparse` so it takes:

- `people`: positional, a whole number;
- `--tip`: an option, a whole-number percentage, default 0.

Then print `Each of 3 pays 1996 cents`, where the tip is added first, in whole cents: `to_pay + to_pay * tip // 100`, then divided by `people` with `//`.

Press **Run** to see `argparse` refuse the missing argument, then **Check**. Press **Reset** to go back to the starting file.

## Hint

The option's name is written with its dashes, `"--tip"`, but read without them: `args.tip`.

## Check

The check runs `main.py` with `3`, `3 --tip 10`, `--tip 15 4` (options may come first) and `1 --tip 0`, and each must print the one right line with exit code 0. With no arguments, `three`, and `3 --tip ten`, it must exit with code 2, as `argparse` does. No message shows a right value.
