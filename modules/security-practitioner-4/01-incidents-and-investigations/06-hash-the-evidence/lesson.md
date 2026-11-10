+++
key = "hash-the-evidence"
work_area = "editor"
editable = ["main.py", "custody.txt", "firewall-rules.txt", "proxy.log", "bkg-02 processes.txt"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Hash the evidence

## Concept

**Checking files against a list** (part 1) hashed each file's bytes, read with `"rb"`. A custody record needs four more habits:

- A name can hold a space. `.split(maxsplit=2)` cuts a line at its first two runs of spaces only, so the rest stays whole.
- Hex can arrive in capitals. Compare with `.lower()` on both sides.
- A listed file may be gone: `os.path.isfile(name)` is `False` for it.
- Skip blank lines: `if not line.strip(): continue`.

Collect the names in a list as you go, and print once the loop ends, so you know when nothing was found.

## Example

A library checks its scanned council minutes:

```python
import os
line = "AB12  4096  minutes 2025.pdf"
print(line.split(maxsplit=2))
print(line.split())
print("AB12".lower() == "ab12")
print(os.path.isfile("gone.pdf"))
```

Output, in a folder with no `gone.pdf`:

```
['AB12', '4096', 'minutes 2025.pdf']
['AB12', '4096', 'minutes', '2025.pdf']
True
False
```

Without `maxsplit`, the name is cut in two. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

On Saturday Sam collected three files from the booking server `bkg-02` and wrote each one's SHA-256, size in bytes and name into `custody.txt`. Today Tom hands them to the forensic firm, and first needs to know whether any has changed since.

Write `main.py` so it reads `custody.txt`, hashes each file it lists, and prints:

- the name of each file whose SHA-256 no longer matches, one per line, in `custody.txt`'s order, exactly as `custody.txt` writes it;
- or `all match` if every file matches.

A file listed in `custody.txt` but missing from the folder counts as changed: print its name too. Work it out from the files: the check also runs your code on other folders, where `custody.txt` may be in capitals or end with a blank line.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

The sizes all still match: a file can change and keep its size. Loop over `open("custody.txt").read().splitlines()`, take the hash from the first part and the name from the third, and append the name to a list when the file is missing or its hash differs.

## Check

`main.py` must print `proxy.log` with your files, worked out from them: one line of it was edited and its size kept. `all match` may be in any capitals; blank lines and spaces at either end of a line are ignored.

The check then copies `main.py` into seven scratch folders and runs it in each:

| Folder | What's different | Answer |
|---|---|---|
| 1 | another file changed, its size kept; an unchanged one saved later | `firewall-rules.txt` |
| 2 | nothing changed | `all match` |
| 3 | two changed, `custody.txt` not in alphabetical order | both, in its order |
| 4 | `custody.txt` in capitals, extra spaces, Windows line endings, a blank last line | `bkg-02 processes.txt` |
| 5 | an unchanged file with Windows line endings | the other, changed one |
| 6 | a listed file missing | its name |
| 7 | other names, one with a space | that one |

Each likely mistake gets its own message: reading in text mode and encoding (folder 5), MD5 or SHA-1, comparing sizes or modification times, every name or every match printed, capitals compared as they are (folder 4), stopping at the first difference or sorting (folder 3), a blank line not skipped, a name cut at its space, a missing file not checked for, a typed-in answer, and `all match` printed after names.

It draws on: **Checking files against a list**, **Chain of custody**; the Python course's files, lists, loops and strings.
