+++
key = "assert"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Writing a test: assert

## Concept

`assert` is Python's simplest test. It's followed by a condition:

```python
assert area(3, 4) == 12
```

If the condition is `True`, nothing happens and the program carries on. If it's `False`, the program stops with `AssertionError`, pointing at that line. Add a comma and a message to say what was expected: `assert area(3, 4) == 12, "3 by 4 should be 12"`.

So a file of asserts that runs to the end, printing nothing, means every check passed.

A test should compare the result with an answer you worked out yourself, not with the function's own output. `assert area(3, 4) == area(3, 4)` can never fail, so it tests nothing.

## Example

```python
def first_word(text):
    return text.split()[0]

assert first_word("hello there") == "hello"
assert first_word("  spaced out") == "spaced"
print("All tests passed")
```

**Run** prints `All tests passed`. Change `[0]` to `[1]` and **Run** again: it stops with `AssertionError` on the first `assert`.

## Try it

`main.py` has a working function, `initials(name)`, which gives back the first letter of each word in a name, in capitals: `initials("Ada Lovelace")` is `"AL"`. Leave it as it is. Below it, write at least three `assert` lines that test it:

- a two-word name;
- a three-word name;
- a name typed all in lower case.

Then print `All tests passed`. Press **Run**: if it prints that, your tests pass. Then press **Check**, which also runs your tests against some broken versions of `initials`: good tests catch them. Press **Reset** to go back to the starting file.

## Hint

Work out each expected answer by hand: `initials("grace brewster hopper")` should be `"GBH"`.

## Check

`main.py` must have at least three `assert` lines, and must run to the end (printing `All tests passed`) with the right `initials`. Then the check swaps in three broken versions of `initials` (one that gives back only the first initial, one that doesn't capitalise, and one that stops after two words) and each must make one of your asserts fail. An assert that compares `initials` with itself can't catch anything.
