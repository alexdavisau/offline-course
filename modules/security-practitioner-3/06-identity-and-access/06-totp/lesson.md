+++
key = "totp"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Make a TOTP code

## Concept

**HOTP** (RFC 4226) turns a shared secret and a counter into a short code:

1. pack the counter as 8 bytes, **big-endian** (biggest byte first);
2. make the HMAC-SHA1 of those bytes with the secret;
3. **truncate**: the last byte's low 4 bits say where to take 4 bytes from; clear their top bit and keep the last 6 or 8 digits.

**TOTP** (RFC 6238) is HOTP with the counter taken from the clock: the **time step** is the Unix time in seconds divided by 30, rounded down. The phone and the server each work it out, so their codes match without either sending one.

In Python, `//` divides and rounds down, `struct.pack(">Q", n)` gives `n` as 8 big-endian bytes, and `.digest()` gives an HMAC as bytes, where `.hexdigest()` gave text:

```python
h = hmac.new(k, m, hashlib.sha1)
d = h.digest()
```

## Example

A vet clinic's door keypad works out its step:

```python
import struct

t = 3000
step = t // 30
print(step)
print(struct.pack(">Q", step).hex())
```

Output:

```
100
0000000000000064
```

100 is `64` in hex, in the last of the 8 bytes. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur's VPN is moving to TOTP codes, and Sam wants proof that the code behind it follows the standard. `main.py` has RFC 6238's published test secret and a function, `totp(key, t)`, that does the packing and truncating already, with two gaps:

1. the time step for `t`;
2. the HMAC-SHA1 of `counter`, made with `key`, as bytes.

Fill them in. The RFC publishes the 8-digit code for `t = 59`: `94287082`, so you'll know when it's right. The check calls `totp` itself, at the RFC's other test times and with another key, then runs `main.py`, which must still print the code for `t = 59`.

Press **Run** to see the code, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If the code for `t = 59` is wrong, print `step` first: 59 seconds is still inside the second 30-second window, which is step 1, not 2.

## Check

`totp` must still take two parameters. It's called with the RFC's secret at RFC 6238 Appendix B's SHA-1 times, 59, 1111111109, 1234567890, 2000000000 and 20000000000, and must return each published 8-digit code as text (`07081804` keeps its leading 0), then with another key, at another time. Then `main.py` runs and must print `94287082` on a line of its own.

A wrong code is matched against the likely mistakes, and the message names the one made: `round(t / 30)` for the step, `t` itself as the counter, a step typed in, SHA-256, `key` and `counter` swapped in `hmac.new`, the step packed in 4 bytes, little-endian or as text, 6 digits, a number instead of text, and the global `secret` used instead of `key`. `.hexdigest()` crashes the truncation, and the message says to use `.digest()`.
