+++
key = "catch-the-bugs"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["raise", "assert", "unittest", "what-is-an-edge-case", "test-first"]

[check]
type = "criteria"

[[check.items]]
name = "your tests pass on the right split_bill"
[check.items.check]
type = "python"
script = "check.py"
args = ["good"]
timeout_secs = 20

[[check.items]]
name = "they catch the lost cents"
[check.items.check]
type = "python"
script = "check.py"
args = ["remainder"]
timeout_secs = 20

[[check.items]]
name = "they catch the extra cents going to the wrong people"
[check.items.check]
type = "python"
script = "check.py"
args = ["order"]
timeout_secs = 20

[[check.items]]
name = "they catch a forgotten tip"
[check.items.check]
type = "python"
script = "check.py"
args = ["tip"]
timeout_secs = 20

[[check.items]]
name = "they catch a missing refusal"
[check.items.check]
type = "python"
script = "check.py"
args = ["refuse"]
timeout_secs = 20

[run]
python = "main.py"
+++
# Project: tests that catch the bugs

## Concept

This is the chapter's project. There's no new idea in it. `main.py` has a function that splits a bill fairly, and it works. Your job is to write the tests that would catch someone breaking it later. The check plays that someone: it breaks the function in four different ways, and each goal ticks off when your tests catch one.

## Example

One test of the kind you'll need, for a different function, `halve(n)`, which refuses a negative number:

```python
def test_refuses_negative(self):
    with self.assertRaises(ValueError):
        halve(-4)
```

The test passes only if `halve(-4)` raises a `ValueError`. If it gives back a value instead, or raises a different error, the test fails.

## Try it

Here's what `split_bill(total, people, tip_percent=0)` in `main.py` does, from its docstring:

- `total` is the bill in cents, and `tip_percent` a whole-number percentage added on top, rounded down to the cent;
- it gives back a list of what each person pays, in cents, adding up to exactly the bill plus the tip;
- when the cents don't divide evenly, the first people in the list pay one cent more: `split_bill(1000, 3)` is `[334, 333, 333]`;
- fewer than 1 person raises `ValueError`.

Leave `split_bill` as it is. Below it, write a `unittest` test class that checks each of those rules, then **Run** it until it prints `OK`. Goals tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

Think about edges for each rule: a bill that divides evenly and one that doesn't, a tip that needs rounding down, 0 people.

## Check

Five named goals. The first runs your tests against the right `split_bill`, and they must all pass (with at least four `test_` functions, run by `unittest.main()` under the main guard). Each of the others swaps in a broken `split_bill` and runs your tests again, and at least one of them must fail:

- **the lost cents:** a version where everyone pays the bill divided evenly, rounded down, so a cent or two go missing;
- **the extra cents going to the wrong people:** a version where the last people, not the first, pay the extra cent;
- **a forgotten tip:** a version that ignores `tip_percent`;
- **a missing refusal:** a version that gives back an empty list for 0 people instead of raising.

A broken version only counts as caught while your tests still pass on the right one.
