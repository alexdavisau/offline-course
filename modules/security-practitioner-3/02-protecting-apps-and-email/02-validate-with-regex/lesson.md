+++
key = "validate-with-regex"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Validate with regex

## Concept

Python's `re` module runs a pattern from the Regex course on a value. To validate, use `re.fullmatch(pattern, text)`: the pattern must cover the whole text, and the answer is a match, or `None` when it doesn't fit.

```python
import re
# a match:
re.fullmatch(r"[0-9]{4}", "3000")
# None:
re.fullmatch(r"[0-9]{4}", "3000x")
```

Write patterns as **raw strings**, `r"…"`, so Python leaves each backslash for `re`.

Three traps, from **Anchors: ^ and $** and **Shortcuts: \d, \w and \s**:

- `re.match` checks only the start, so `30000` passes `[0-9]{4}`;
- `$` also matches just before a final line break;
- `\d` accepts digits from other scripts, such as `٣`; write `[0-9]`.

A yes-or-no function should return `True` or `False`, not the match: `re.fullmatch(…) is not None` gives that.

## Example

A library's card numbers are `B` and five digits:

```python
import re

def card_ok(text):
    m = re.fullmatch(r"B[0-9]{5}", text)
    return m is not None

print(card_ok("B10432"))
print(card_ok("B10432\n"))
print(card_ok("b10432"))
```

Output:

```
True
False
False
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Ana's parcel lookup takes references from the tracking page, the handheld scanners and two partners' systems. `main.py` has a function, `valid_ref(text)`, that refuses everything.

Make it return `True` only when the whole text is a parcel reference: a capital `LK`, a hyphen, then exactly six digits from 0 to 9. Anything else gives `False`: small letters, a space or line break before or after, extra characters, or an attack tacked on the end.

Press **Run** to try the two lines at the bottom, then press **Check**: it calls `valid_ref` on references and attacks you haven't seen. Press **Reset** to go back to the starting file.

## Hint

If a reference with extra characters on the end gets through, look at which `re` function you call. If a line break gets through, it's `$`.

## Check

`valid_ref` must be defined with one parameter and return `True` or `False` (not a match object or `None`). It's called on five valid references the lesson doesn't show, and on sixteen invalid texts, in this order: an injection tacked on the end, seven digits, a final line break, `lk-` and `Lk-`, six Arabic-Indic digits, six full-width digits, text before, a space before, a space after, five digits, no hyphen, a letter among the digits, a dash for the hyphen, two references run together and an empty text. The first wrong answer is reported with the text and why it's wrong. `re.fullmatch` with `[0-9]{6}` is the taught answer; `\d` with `re.ASCII` passes too. Mistakes and their messages: `re.match` or `re.search` with `^…$` (the line break gets through), `re.IGNORECASE`, `\d` without `re.ASCII`, returning the match, and a list of the shown references.
