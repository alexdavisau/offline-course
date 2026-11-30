+++
key = "test-first"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 20

[run]
python = "main.py"
+++
# Tests first, then the code

## Concept

You can write the tests **before** the function. It sounds backwards, but it makes you decide what the function should do, edges included, while you're thinking about that rather than about code. Then you write the function until every test passes.

The steps go round in a loop:

1. write a test for one thing the function should do, and **Run**: it fails, because the code isn't there yet;
2. write just enough code to make it pass;
3. tidy the code, with the tests to tell you nothing broke;
4. back to step 1, for the next thing.

When the tests pass, you're done, and the tests stay behind to protect the function from later changes.

## Example

Tests for a function that isn't written yet:

```python
class PluralTests(unittest.TestCase):
    def test_one(self):
        self.assertEqual(plural(1, "cup"), "1 cup")

    def test_many(self):
        self.assertEqual(plural(3, "cup"), "3 cups")

    def test_none(self):
        self.assertEqual(plural(0, "cup"), "0 cups")
```

Until `plural` is written, **Run** reports three errors: `NameError: name 'plural' is not defined`.

## Try it

`main.py` already has the tests, for a function `badge(name)` that turns a name into the text for a name badge:

- extra spaces at the start and end are dropped, and each word starts with a capital and has the rest in lower case: `"  sam  "` gives `"Sam"`, and `"jo SMITH"` gives `"Jo Smith"`;
- a name of two or more words keeps only the first and last words: `"mary jane watson"` gives `"Mary Watson"`;
- an empty name, or one of only spaces, gives `"Guest"`.

**Run** it first and see the tests fail. Then write `badge` above the test class until **Run** prints `OK`. Don't change the tests. Press **Check** when they pass. Press **Reset** to go back to the starting file.

## Hint

`name.split()` drops the extra spaces and gives back the words, and an empty list when there are none. `.title()` capitalises a word.

## Check

The check runs your `badge` on the lesson's tests and on its own (including a single word with capitals in odd places, a name of five words, and a tab instead of spaces). No message shows a right value.
