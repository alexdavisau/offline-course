"""totp: the learner fills two lines of totp(key, t), the time step and the
HMAC-SHA1, so that it returns RFC 6238's 8-digit codes, and main.py prints the
code for t = 59.

totp is called on RFC 6238 Appendix B's SHA-1 times (59, 1111111109, 1234567890,
2000000000 and 20000000000) with the RFC's secret, then with another key, so a
step or a code typed in for t = 59 fails. A wrong code is matched against the
likely mistakes (controller ruling 3) to name the one made: round(t / 30), t
itself as the counter, the step packed in another form, SHA-256, key and counter
swapped, 6 digits, a number instead of text, and the global secret used instead
of the key passed in.
"""

import hashlib
import hmac
import os
import struct
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

SECRET = b"12345678901234567890"
OTHER = b"lsk_test_K4dP9wQ2mX7rT1vB8nF3hZ6c"

# RFC 6238 Appendix B, SHA-1 column (8 digits).
RFC = [(59, "94287082"), (1111111109, "07081804"), (1234567890, "89005924"),
       (2000000000, "69279037"), (20000000000, "65353130")]


def code(key, t, step=None, digest=hashlib.sha1, counter=None, swap=False, digits=8):
    """TOTP as RFC 6238 makes it, or with one of the likely mistakes."""
    s = t // 30 if step is None else step
    c = struct.pack(">Q", s) if counter is None else counter(s)
    mac = hmac.new(c, key, digest).digest() if swap else hmac.new(key, c, digest).digest()
    offset = mac[-1] & 0x0F
    part = struct.unpack(">I", mac[offset:offset + 4])[0] & 0x7FFFFFFF
    return str(part % 10 ** digits).zfill(digits)


assert all(code(SECRET, t) == want for t, want in RFC)

CASES = [(SECRET, t, want, f"at t = {t}") for t, want in RFC]
CASES.append((OTHER, 1793750400, code(OTHER, 1793750400), "with another key, at t = 1793750400"))

HEX_HELP = "mac must be bytes: end the HMAC line with .digest(), not .hexdigest()"
_real_report = checkkit.report


def _report(failures):
    _real_report([f"{f}: {HEX_HELP}" if "for &: 'str'" in f else f for f in failures])


checkkit.report = _report


def mistake(key, t, got, label):
    """A message naming the mistake that gives `got`, or a general one."""
    if isinstance(got, int) and not isinstance(got, bool):
        return (f"{label}, totp returned a number, not text: keep the starter's return line, "
                "which keeps a code's leading 0s")
    if not isinstance(got, str):
        return f"{label}, totp returned {type(got).__name__}, not the code as text"
    if got == "00000000" and code(key, t) != got:
        return f"{label}, totp returned 00000000: fill in the step line and the HMAC line"
    if len(got) != 8:
        return (f"{label}, totp returned {len(got)} characters: the code has 8 digits, "
                "code % 10 ** 8, as the starter's return line has it")
    tries = [
        (code(key, t, step=round(t / 30)),
         "the step was rounded to the nearest whole number: round() rounds up from .5, "
         "but the step is t // 30, always rounded down"),
        (code(key, t, step=t), "t itself was used as the counter: the counter is the time step, t // 30"),
        (code(key, t, step=1),
         "it's step 1's code, t = 59's, whatever t is: work the step out from t, t // 30, and don't type "
         "the step or the code in"),
        (code(key, t, digest=hashlib.sha256),
         "the HMAC was made with SHA-256: this secret and these codes are for HMAC-SHA1, hashlib.sha1"),
        (code(key, t, swap=True),
         "key and counter are swapped in hmac.new: the key comes first, hmac.new(key, counter, hashlib.sha1)"),
        (code(key, t, counter=lambda s: struct.pack(">I", s)),
         'the step was packed in 4 bytes: the counter is 8 bytes, big-endian, struct.pack(">Q", step)'),
        (code(key, t, counter=lambda s: struct.pack("<Q", s)),
         'the step was packed little-endian: the counter is 8 bytes, big-endian, struct.pack(">Q", step)'),
        (code(key, t, counter=lambda s: str(s).encode()),
         'the step was turned into text: the counter is 8 bytes, big-endian, struct.pack(">Q", step)'),
        (code(SECRET, t), "it's the code for the RFC's secret, not this key: use the key passed in, key, not secret"),
    ]
    for wrong, why in tries:
        if got == wrong:
            return f"{label}, {why}"
    return (f"{label}, totp returned {got!r}, which isn't the RFC's code: check the step line "
            "and the HMAC line")


def run():
    params = checkkit.function_params(path, "totp")
    if params is None:
        return "main.py should define totp(key, t) at the top level, as the starter did: put it back"
    if len(params) != 2:
        return "totp should take two parameters, key and t, as the starter's did"
    m = checkkit.load_module(path)
    for key, t, want, label in CASES:
        got, _ = checkkit.call(m, "totp", (key, t), label=label)
        if got != want:
            return mistake(key, t, got, label)
    printed = checkkit.run_script(path)
    lines = [line.strip() for line in printed.splitlines() if line.strip()]
    if RFC[0][1] not in lines:
        return "main.py should print totp(secret, 59), the 8-digit code, on a line of its own"
    return None


msg = run()
checkkit.report([msg] if msg else [])
