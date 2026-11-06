+++
key = "hash-the-files"
work_area = "editor"
editable = ["main.py", "manifest.txt", "firmware/handheld.bin", "firmware/dock-reader.bin", "firmware/cold-room.bin", "firmware/label-printer.bin"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Checking files against a list

## Concept

To hash a file, hash its bytes. `open(name, "rb").read()` gives them: `"rb"` means read, as bytes, exactly as stored.

Without `"rb"`, `open(name).read()` gives the file as text, and two methods take text apart:

- `.splitlines()` gives a list of its lines;
- `.split()` cuts one line at its spaces into a list of words.

A **manifest** lists each file's published hash beside its name, the way `sha256sum` prints them. To check a download, hash each file and compare the whole hash with its line. All 64 characters matter: a printout that shortens hashes to their first 8 and last 4 can hide a difference in the middle.

## Example

A program that reads itself, then splits a bakery's manifest line:

```python
data = open("main.py", "rb").read()
print(len(data))
lines = open("main.py").read().splitlines()
print(len(lines))
print(lines[0])
print("9f2c41ab  bakery-menu.txt".split())
```

Output, once these six lines are all of `main.py`:

```
174
6
data = open("main.py", "rb").read()
['9f2c41ab', 'bakery-menu.txt']
```

The file is 174 bytes in 6 lines, and `.split()` cut the manifest line into its hash and its name. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Ben Tasker has downloaded new firmware for four of Larkspur's devices into `firmware/`, with the maker's `manifest.txt`. Before any device gets an update, every file must match its published hash.

The first lines of `main.py` already read the manifest into two lists that line up: `names[0]` is the first file's name and `published[0]` its published hash.

Below them, hash each file (its path is `"firmware/"` followed by its name) and print the name of the one whose hash doesn't match, and nothing else. Work it out from the files: the check also runs your code on another set of files.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

Loop over the positions with `range(len(names))`, so `names[i]` and `published[i]` stay together. Compare the whole hash: the odd one out matches at both ends.

## Check

`main.py` must print exactly one line, `cold-room.bin` (with or without `firmware/` in front), worked out from the files: its published hash differs from its real one in the middle only (characters 29 to 36), so a comparison of the ends misses it. The check then copies `main.py` into a scratch folder holding the same four names with other contents and a manifest in which `label-printer.bin` is the odd one out, runs it there, and expects `label-printer.bin`. Mistakes and their messages: the name typed in (right here, wrong in the scratch folder); every file printed, or none; a file read as text and encoded (passes here, since the files are plain text, which the Concept's `"rb"` avoids); hashes compared on their first and last characters only (prints nothing); the published list printed.
