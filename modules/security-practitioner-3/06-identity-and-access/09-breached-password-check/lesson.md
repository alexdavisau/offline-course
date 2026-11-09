+++
key = "breached-password-check"
work_area = "editor"
editable = ["main.py", "breached.txt"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Check a password against a breach list

## Concept

Part of **compromised credential monitoring** is refusing a password that's already in breach data. Full breach lists hold billions of hashes, so a site usually asks a lookup service, without giving the password away: it hashes the password with SHA-1, and **only the first 5 hex characters leave the computer**. The service sends back every listed hash that starts with them, often hundreds, and the match on the whole hash happens locally. The service learns only that the password is one of many (**k-anonymity**).

`hashlib.sha1` works as `hashlib.sha256` did in **Hashing in Python**, and `open(name).read().splitlines()` gives a file's lines without their line endings, as in **Checking files against a list**. `in` tests whether a list holds a value:

```python
print("kiwi" in ["fig", "kiwi"])
```

That prints `True`.

## Example

A library checks what would leave its computer for a lookup:

```python
import hashlib

b = "bookworm".encode()
h = hashlib.sha1(b).hexdigest()
print(h.upper()[:5])
print(len(h))
```

Output:

```
56F46
40
```

Only those 5 characters would be sent. The other 35 stay on the library's computer for the local match. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur's new password form must refuse any password in its breach list. `breached.txt` holds the list, offline: the SHA-1 of each listed password in upper-case hex, one per line. Every password in it and in this lesson is a made-up or well-known example, never a real person's.

In `main.py`, make `is_breached(password)` return `True` when the password's whole SHA-1 is a line of `breached.txt`, and `False` otherwise. The check calls it on passwords this lesson doesn't show, listed and unlisted, so work it out from the file.

Press **Run** to try the two at the bottom, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

If a listed password comes back `False`, print the hash you make and a line of the file side by side: look at the letters' case, and at what's left at the end of each line.

## Check

`is_breached` must take one parameter and return `True` or `False`, and `breached.txt` must be the lesson's list. It's called first on seven listed passwords, including the file's first and last lines, which must give `True`, then on five unlisted ones, which must give `False`: `gravel-orchid-8848`, whose SHA-1 starts with the same 5 characters as a listed hash (so matching on the prefix alone fails), `PASSWORD` (a listed password in capitals), `password ` with a space after it, a passphrase and an empty password.

When a listed password comes back `False`, the message names the likeliest cause from the code: hashing with MD5, comparing lower-case hex with the upper-case list, hashing the password with a newline after it, or leaving each line's newline on (`readlines()` without `.strip()`).
