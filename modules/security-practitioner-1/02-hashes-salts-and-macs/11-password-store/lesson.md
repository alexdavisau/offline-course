+++
key = "password-store"
work_area = "editor"
editable = ["main.py", "kdf.py", "store.txt"]
project = true
builds_on = ["hash-a-message", "salts", "salt-and-hash", "stretch-the-store", "hmac-a-message"]

[check]
type = "criteria"

[[check.items]]
name = "old records still let the right password in"
[check.items.check]
type = "python"
script = "check.py"
args = ["old"]
timeout_secs = 15

[[check.items]]
name = "matching old records are upgraded"
[check.items.check]
type = "python"
script = "check.py"
args = ["upgrade"]
timeout_secs = 15

[[check.items]]
name = "new records are checked properly"
[check.items.check]
type = "python"
script = "check.py"
args = ["new"]
timeout_secs = 15

[[check.items]]
name = "wrong passwords are refused"
[check.items.check]
type = "python"
script = "check.py"
args = ["wrong"]
timeout_secs = 15

[[check.items]]
name = "compared safely"
optional = true
[check.items.check]
type = "python"
script = "check.py"
args = ["safe"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: upgrade the password store

## Concept

This is the chapter's project. There's no new idea in it: you'll use hashing, salts, stretching and safe comparison together.

Larkspur's driver app has a store of password records. Six are old, from before anyone thought about it: a plain SHA-256 of the password, in hex. Two are new, for staff who joined since: `pbkdf2$10000$salt$hash`, as in **Stretching with PBKDF2**.

The old passwords can't be read back, so they can't be converted in one go. The usual fix is to **rehash at login**: when someone logs in with the right password, it's in your hands for a moment, so make a new stretched record from it and keep that instead.

## Example

One step, on different data: a library's members' records come in two kinds, and a function tells them apart.

```python
def kind(record):
    parts = record.split("$")
    if parts[0] == "v2":
        return "new"
    return "old"

print(kind("5f4dcc3b5aa765d61d83"))
print(kind("v2$9a1c$77be"))
```

Output:

```
old
new
```

## Try it

Write `login(password, record)` in `main.py`. `record` is one stored record, old or new; `login` gives back:

- `None` if the password is wrong;
- for the right password on an **old** record, a new record to keep instead: `pbkdf2$10000$salt$hash`, with a fresh salt from `secrets.token_hex(16)` and the hash from `kdf.pbkdf2_sha256` at 10,000 iterations (or more, up to 20,000, if you choose; the record says how many), in hex;
- for the right password on a **new** record, the same record, unchanged. Read its iterations from the record. If it has fewer iterations than you now use, you may give back an upgraded record instead.

The bottom of `main.py` tries two logins from `store.txt` (each line is `name:record`): Ben's old record, whose test password is `tundra-meadow-72`, and Sam's new one, `ember-orbit-59`. The check uses records of its own.

Goals tick off one at a time. Stretch goal: compare every hash with `hmac.compare_digest`. Press **Run** to try it, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

Tell the two kinds apart first, as the Example does: an old record has no `$` in it, so `split("$")` gives one part.

## Check

Four named goals, plus a stretch goal, each checked on its own with records the check makes:

- **old records still let the right password in:** three old records (plain SHA-256 hex); the right password gives back something other than `None`.
- **matching old records are upgraded:** what comes back is `pbkdf2$<count>$<32 hex>$<64 hex>`, with a count from 10,000 to 20,000 (a lower one fails, and so does a higher one, which the check can't verify in its time; any whole number over 20,000 written in `main.py` fails every goal the same way), and verifies against the password (worked out by the check's own PBKDF2, not `kdf.py`); two logins with the same old record give different salts; `random` isn't imported.
- **new records are checked properly:** new records at 10,000, 2,000 and 1,000 iterations; the right password gives back the same record, unchanged, or a valid upgrade to more iterations than the record had (at least 10,000); a 10,000-iteration record re-salted at 10,000 fails.
- **wrong passwords are refused:** once the right password gets in on an old and a new record (refusing everything can't pass), `None` for a wrong password on old and new records, including one that differs only in case and an empty one; `False` fails.
- **compared safely** (stretch): `main.py` calls `hmac.compare_digest` and compares no two worked-out values with `==` or `!=` (comparing with a constant, such as `parts[0] == "pbkdf2"`, is fine).

Any use of `hashlib.pbkdf2_hmac` or `scrypt` fails every goal with the friendly message pointing at `kdf.py`.

It draws on: Hashing in Python; Salts; Salting a password; Stretching with PBKDF2; and Proving a message with an HMAC.
