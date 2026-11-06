+++
key = "stretch-the-store"
work_area = "editor"
editable = ["main.py", "kdf.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Stretching with PBKDF2

## Concept

Real code stretches with `hashlib.pbkdf2_hmac`, or a bcrypt or Argon2 library. **This course's Python doesn't have `pbkdf2_hmac`**, so `kdf.py` in your folder does the same job, byte for byte. Your own Python may have it, so it can work when you press **Run** and still fail the check: use `kdf.py`.

- `import kdf` brings in `kdf.py` from the same folder: the file's name, without `.py`.
- `kdf.pbkdf2_sha256(pw, salt, n)` gives back 32 bytes, stretched from the password `pw` and the salt over `n` iterations. Password and salt can be text.
- `.hex()` turns bytes into hex text, as `.hexdigest()` does for a hash.

A stretched record stores the iteration count too: `pbkdf2$iterations$salt$hash`. A count read back from a record is text, and `int()` turns it into a whole number:

```python
print(int("250") + 1)   # 251
```

## Example

```python
import kdf

key = kdf.pbkdf2_sha256("open sesame", "a1b2", 5)
print(len(key))
print(key.hex())
```

Output:

```
32
833557e64aa7edfed170a1b38a5de1b4d4deaa51ce72b67aaa95c8077c6eeb4d
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur's salted records are a good start, but SHA-256 is fast. `main.py` holds salted `make_record` and `check` functions. Rewrite them to stretch:

1. `make_record(password)` makes a salt with `secrets.token_hex(16)`, stretches the password and the salt with `kdf.pbkdf2_sha256` at 10,000 iterations (the salt passed as the text it is), and gives back `pbkdf2$10000$salt$hash`, the hash in hex.
2. `check(password, record)` takes the iterations and the salt from the record and gives back `True` or `False`. Read the count from the record: older records have other counts.

You don't need to change `kdf.py`. Press **Run** to try your code, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

`record.split("$")` gives four parts: the word `pbkdf2`, the count, the salt and the hash. The count needs `int()` before `kdf` can use it.

## Check

- `make_record` must give back `pbkdf2$10000$<32 hex>$<64 hex>`, whose hash is PBKDF2-HMAC-SHA256 of the password with the salt's text at 10,000 iterations (worked out by the check's own copy, so an edited `kdf.py` doesn't help); two calls must differ; `random` must not be imported.
- `check` must give back `True` for the right password and `False` for a wrong one, on its own records and on records the check makes at 1,000 and 3,000 iterations (so the count must be read from the record).
- Any use of `hashlib.pbkdf2_hmac` or `hashlib.scrypt` fails with a friendly message pointing at `kdf.py`: the sandbox's Python has neither, and the check fails it in the local app too, where the learner's own Python might.

Mistakes and their messages: `pbkdf2_hmac` called; 10,000 assumed in `check`; the count left as text (`kdf` raises a `TypeError`); the old SHA-256 kept; the salt passed as `bytes.fromhex(salt)`; the record's parts in another order.
