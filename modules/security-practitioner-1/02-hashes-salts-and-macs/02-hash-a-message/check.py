"""hash-a-message: main.py prints the SHA-256 of message, worked out, not typed in.

main.py is run with message swapped for three messages; each run must print exactly
that message's SHA-256 as 64 lowercase hex characters.
"""

import hashlib
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
MESSAGES = ["release pallet 4471 to bay 3", "release pallet 4472 to bay 3", "Café crème at bay 9"]


def problem(printed, message, label):
    lines = [line.strip() for line in printed.strip().splitlines()]
    want = hashlib.sha256(message.encode()).hexdigest()
    if not lines:
        return f"{label}, main.py printed nothing: print the hash"
    if len(lines) > 1:
        return f"{label}, main.py printed {len(lines)} lines: print only the hash, on one line"
    got = lines[0]
    if got == want:
        return None
    if got.startswith("b'") or got.startswith('b"'):
        return f"{label}, main.py printed raw bytes: use .hexdigest() for the hash as text"
    if got == want.upper():
        return None
    if len(got) == 32:
        return f"{label}, the hash printed has 32 characters: that's MD5, not SHA-256"
    if len(got) == 40:
        return f"{label}, the hash printed has 40 characters: that's SHA-1, not SHA-256"
    if len(got) != 64:
        return f"{label}, main.py printed {got!r}, which isn't a SHA-256 in hex (64 characters)"
    return f"{label}, the hash printed isn't the SHA-256 of message: hash message itself, encoded"


fails = []
outputs = []
for message in MESSAGES:
    label = f"with message = {message!r}"
    printed = checkkit.run_with(path, {"message": message}, label)
    outputs.append(printed.strip())
    msg = problem(printed, message, label)
    if msg:
        if message != MESSAGES[0] and outputs[0] == printed.strip():
            msg = f"{label}, main.py printed the same hash as for the first message: work it out from message, don't type it in"
        fails = [msg]
        break
checkkit.report(fails)
