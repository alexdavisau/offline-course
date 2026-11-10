+++
key = "salt-and-hash"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Salting a password

## Concept

`import secrets` brings in Python's module for security-grade random values:

- `secrets.token_hex(16)` gives 16 random bytes as 32 hex characters: a good salt.
- Use `secrets`, never `random`, for anything security depends on. `random` is built for games and simulations: anyone who sees enough of its output (624 of its 32-bit numbers, for Python's) can work out every number that follows.

A store keeps the salt and the hash together in one text, with a `$` between them. To take a record apart, `.split("$")` cuts it at each `$`:

```python
parts = "ab12$cd34".split("$")
print(parts[0])   # ab12
print(parts[1])   # cd34
```

To check a password later, take the salt from the record, hash it with the password the same way, and compare.

## Example

```python
import secrets

code = secrets.token_hex(4)
print(code)
print(len(code))
print("red$green$blue".split("$")[2])
```

Output (your code will differ: it's random):

```
9b1f03ac
8
blue
```

Copy it into `main.py` and press **Run** a few times to see it for yourself.

## Try it

Larkspur's driver app stores a plain SHA-256 of each password. Write the two functions in `main.py` for salted records instead:

1. `make_record(password)` makes a salt with `secrets.token_hex(16)`, hashes the salt followed by the password (`salt + password`, encoded) with SHA-256, and gives back `salt$hash`: the salt, a `$`, then the hash in hex.
2. `check(password, record)` gives back `True` if `password` matches `record`, and `False` if it doesn't.

The check calls them with its own passwords and records. Press **Run** to try them, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`check` must use the salt stored in the record. A new salt would give a different hash, even for the right password.

## Check

- `make_record` must give back `<32 hex>$<64 hex>`, where the hash is the SHA-256 of salt + password; two calls with the same password must give different records; and `main.py` must not import `random`.
- `check` must give back `True` for the right password and `False` for a wrong one, on its own records and on two records the check makes with fixed salts (so it must read the salt from the record).

Mistakes and their messages: `random` instead of `secrets`; the password hashed without the salt; password + salt in the other order; a salt of the wrong length; one fixed salt for everyone; `check` making a new salt; `check` giving back text or `None`.
