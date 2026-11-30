+++
key = "unittest"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 20

[run]
python = "main.py"
+++
# Tests that report: unittest

## Concept

A file of `assert` lines stops at the first failure, so you never learn whether the tests after it pass. The standard library's `unittest` module runs every test, then reports them all.

Its tests are written in a fixed pattern, which the Classes chapter explains properly; for now, copy its shape:

- `class` *Name*`(unittest.TestCase):` holds the tests, indented below it;
- each test is a function whose name starts with `test_` and whose one parameter is `self`;
- inside, `self.assertEqual(result, expected)` checks one result, and `with self.assertRaises(ValueError):` checks that the code indented below it raises that error;
- `unittest.main()`, under `if __name__ == "__main__":`, runs them.

A dot is printed for each test that passes, an `F` for each that fails, then a summary: `OK`, or `FAILED (failures=1)` with what went wrong.

## Example

```python
import unittest


def shout(text):
    return text.upper() + "!"


class ShoutTests(unittest.TestCase):
    def test_word(self):
        self.assertEqual(shout("hi"), "HI!")

    def test_empty(self):
        self.assertEqual(shout(""), "!")


if __name__ == "__main__":
    unittest.main()
```

**Run** prints `..`, then `Ran 2 tests` and `OK`.

## Try it

`main.py` has a working function, `tip(cents, percent)`: the tip on a bill, in whole cents, rounded down. `tip(5000, 10)` is 500, and `tip(999, 15)` is 149. Leave it as it is. Below it, write a `unittest` test class with at least three tests:

- a tip that comes out exact;
- a tip that has to be rounded down from half a cent or more (such as 149.85 cents), where rounding to the nearest cent would go up instead;
- a tip of 0 percent.

Press **Run**: you should see `OK`. Then press **Check**, which also runs your tests against broken versions of `tip`. Press **Reset** to go back to the starting file.

## Hint

Work out each expected tip by hand: `cents * percent // 100`. 15% of 999 cents is 149.85 cents, rounded down to 149.

## Check

`main.py` must define a `unittest.TestCase` class with at least three `test_` functions, run them with `unittest.main()` under the main guard, and they must all pass with the right `tip`. Then the check swaps in broken versions of `tip` (one that rounds to the nearest cent, one that gives back a decimal, and one that's out by a factor of 10), and each must make at least one of your tests fail.
