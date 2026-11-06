+++
key = "hash-a-message"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Hashing in Python

## Concept

The Shell course's **A file's fingerprint: SHA-256** made a hash with a tool. In Python, the `hashlib` module makes one:

```python
import hashlib
h = hashlib.sha256(b"abc")
print(h.hexdigest())
```

- `hashlib.sha256(...)` takes **bytes**, never text: text must be encoded first, or Python stops with a `TypeError`: strings must be encoded before hashing.
- `.hexdigest()` gives the hash as text: 64 hexadecimal characters (0 to 9 and a to f), whatever the length of the input.
- `.digest()` gives the same hash as 32 raw bytes, for code that works on bytes.

The same input always gives the same hash, and one changed character changes it completely.

## Example

```python
import hashlib

note = "door 7 open"
data = note.encode()
print(hashlib.sha256(data).hexdigest())
```

Output:

```
c51d38b70510297b81b7c228dd444f9da08defd383b4618b59eb4b958663a876
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur's dock system sends each instruction with its SHA-256, so a changed instruction can be spotted. `main.py` holds one instruction in `message`.

Print the SHA-256 of `message` as 64 hex characters, worked out from `message`, not typed in: the check also tries your code on other messages.

Press **Run** to see the hash, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`message` is text. Encode it before you hash it, then ask the hash for its hex form.

## Check

`main.py` is run with `message` swapped for three messages (the starter's, one with a single digit changed, and one with an accented letter) and must print exactly one line each time: that message's SHA-256 as 64 hex characters (spaces round it and capitals allowed). Mistakes and their messages: a hash typed in (it doesn't change with the message); 32 or 40 characters (MD5 or SHA-1); the raw `.digest()` bytes; text not encoded (the `TypeError`); nothing printed.
