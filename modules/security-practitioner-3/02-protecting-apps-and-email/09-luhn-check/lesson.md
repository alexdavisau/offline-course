+++
key = "luhn-check"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Check a card number

## Concept

Real card numbers run from 13 to 19 digits; this lesson fixes 16 to keep it simple. The Luhn steps are in **Data loss prevention**; here is the Python they need.

Text works like a list: `len(text)` counts its characters, `text[0]` is the first, and the slice `text[::-1]` gives it reversed. So a loop by position sees each character in turn:

```python
word = "night"
rev = word[::-1]          # "thgin"
# prints 0 t, then 1 h, and so on:
for i in range(len(rev)):
    print(i, rev[i])
```

`text.replace(" ", "")` gives the text with every space removed, and `int("7")` turns one digit into the number 7.

Check that what's left is 16 digits from 0 to 9 with `re.fullmatch` and `[0-9]` (**Validate with regex**) before calling `int`: `.isdigit()` and `int()` also accept digits from other scripts.

## Example

A school library adds up the digits of a barcode typed with spaces:

```python
code = "40 72"
code = code.replace(" ", "")
total = 0
for i in range(len(code)):
    total = total + int(code[i])
print(code, total)
```

Output:

```
4072 13
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Rosa's DLP rule must spot card numbers in the call-centre's notes. `main.py` has a function, `looks_like_card(text)`, that says no to everything.

Make it return `True` when the text, with its spaces removed, is exactly 16 digits from 0 to 9 that pass the Luhn check, and `False` otherwise. Only spaces are removed: a hyphen, a letter or any other character means `False`.

The two numbers at the bottom are published test numbers that card companies give developers, not real cards. Press **Run** to try them, then press **Check**: it calls `looks_like_card` on other test numbers and near misses. Press **Reset** to go back to the starting file.

## Hint

Reverse the digits first: then the digits to double are the ones at odd positions, 1, 3, 5 and so on, which `i % 2 == 1` picks out.

## Check

`looks_like_card` must be defined with one parameter and return `True` or `False`. It's called first on fourteen texts that must give `False`, in this order: a valid number with one digit changed (length alone isn't enough), a number that passes only if the doubling starts at the last digit, one that passes only if 9 isn't subtracted, another one-digit change, two swaps of neighbouring digits, a 15-digit and a 17-digit number that pass Luhn, a number with hyphens, the same digits in Arabic-Indic script, a letter, the number with a word before it, an empty text and a text of spaces. Then on six published test numbers that must give `True`, three plain, then with spaces in groups of four, at the ends and two in a row. The first wrong answer is reported with the text and why. Every number is a published test number or one changed from it; none is a real card.
