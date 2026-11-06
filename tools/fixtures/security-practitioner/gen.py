#!/usr/bin/env python3
"""gen.py: Security practitioner's generated fixtures (course plan section 29).

Dev only: it isn't shipped, and no check ever runs it. It writes the fixture
files below into modules/security-practitioner-N, as plain text that is
committed. Everything is deterministic: a small LCG, never Python's random, so
a newer Python can't change a fixture.

Usage, from the repository root:

    python3 tools/fixtures/security-practitioner/gen.py           # write everything
    python3 tools/fixtures/security-practitioner/gen.py --check   # exit 1 on any drift
    python3 tools/fixtures/security-practitioner/gen.py --facts   # print the planted facts

tests/security_practitioner_python.rs runs --check.

Part 1, Hashes, salts and MACs:

- hash-the-files: firmware/*.bin (four files of about 2 KB, ASCII content) and
  manifest.txt (sha256sum's form: hash, two spaces, name). Planted: one
  published hash differs from its file's real hash in the middle only, so its
  first 8 and last 4 characters still match.
- stretch-the-store and password-store: kdf.py, the course's pure-Python
  PBKDF2-HMAC-SHA256 (the sandbox's Python has no hashlib.pbkdf2_hmac).
- password-store: store.txt, one name:record line per member of staff. Planted:
  six old records (unsalted SHA-256 hex), Joy's and Kenji's identical because
  they share a password, and two new ones (pbkdf2$10000$<salt>$<hash>).

To add a chapter: write a function like part1_hashes() that calls write(), and
add it to CHAPTERS.
"""

import hashlib
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
FILES = {}  # path relative to the repository root -> text
FACTS = []  # lines for --facts


class Lcg:
    """Numerical Recipes' 32-bit LCG: the same numbers on every Python."""

    def __init__(self, seed):
        self.s = seed & 0xFFFFFFFF

    def next(self):
        self.s = (1664525 * self.s + 1013904223) & 0xFFFFFFFF
        return self.s >> 8

    def below(self, n):
        return self.next() % n

    def pick(self, items):
        return items[self.below(len(items))]

    def hex(self, n):
        return "".join("0123456789abcdef"[self.below(16)] for _ in range(n))


def write(path, body):
    FILES[path] = body


def text(lines):
    return "".join(line + "\n" for line in lines)


# ---------------------------------------------------------------------------
# kdf.py: the learner's starter, word for word. Its function is also the one
# this generator uses for the new records, so the two can't disagree.
# ---------------------------------------------------------------------------

KDF = '''"""Key stretching for this course: PBKDF2 with HMAC-SHA256.

The course's Python has no hashlib.pbkdf2_hmac, so this file does the
same job in plain Python. It gives exactly the bytes that
hashlib.pbkdf2_hmac("sha256", password, salt, iterations) gives.
Real code uses the library (or bcrypt, scrypt or Argon2), not a copy
like this one. You don't need to change this file: import it.
"""

import hashlib
import hmac


def pbkdf2_sha256(password, salt, iterations):
    """Stretch password with salt, repeating the work iterations times.

    password and salt can be text or bytes; text is turned into UTF-8
    bytes first. Gives back 32 bytes: use .hex() on them for text.
    """
    if isinstance(password, str):
        password = password.encode()
    if isinstance(salt, str):
        salt = salt.encode()
    if iterations < 1:
        raise ValueError("iterations must be at least 1")
    keyed = hmac.new(password, digestmod=hashlib.sha256)

    def mac(data):
        h = keyed.copy()
        h.update(data)
        return h.digest()

    block = mac(salt + b"\\x00\\x00\\x00\\x01")
    result = int.from_bytes(block, "big")
    for _ in range(iterations - 1):
        block = mac(block)
        result ^= int.from_bytes(block, "big")
    return result.to_bytes(32, "big")
'''


def kdf_function():
    scope = {}
    exec(compile(KDF, "kdf.py", "exec"), scope)
    return scope["pbkdf2_sha256"]


# ---------------------------------------------------------------------------
# Part 1, Hashes, salts and MACs
# ---------------------------------------------------------------------------

SP1 = "modules/security-practitioner-1"
CH2 = SP1 + "/02-hashes-salts-and-macs"

FIRMWARE = ["handheld.bin", "dock-reader.bin", "cold-room.bin", "label-printer.bin"]
TAMPERED = "cold-room.bin"

WORDS = ["harbour", "copper", "lantern", "meadow", "pallet", "willow", "granite", "kestrel",
         "saffron", "tundra", "ember", "quarry", "juniper", "orbit", "falcon", "marble"]
# Six old records (before the upgrade) and two new (Sam and Rosa joined since).
STAFF_OLD = ["ben", "joy", "kenji", "lucia", "nadia", "tom"]
STAFF_NEW = ["sam", "rosa"]
SHARED = ("joy", "kenji")  # one password, two identical old records


def firmware_file(rng, device):
    """About 2 KB of ASCII: a header and hex blocks, like a firmware image's dump."""
    lines = [f"LSK-FW {device} build 3.{rng.below(9)}.{rng.below(20)}",
             "vendor: Larkspur Freight devices",
             "format: hex blocks, 32 bytes per line"]
    for i in range(30):
        lines.append(f"{i * 32:06x} {rng.hex(64)}")
    lines.append("end")
    return text(lines)


def password(rng):
    return f"{rng.pick(WORDS)}-{rng.pick(WORDS)}-{rng.below(90) + 10}"


def part1_hashes():
    rng = Lcg(801)
    lesson = CH2 + "/04-hash-the-files"
    manifest = []
    for name in FIRMWARE:
        body = firmware_file(rng, name[:-4])
        write(f"{lesson}/firmware/{name}", body)
        digest = hashlib.sha256(body.encode()).hexdigest()
        if name == TAMPERED:
            # The published hash differs in the middle only: its first 8 and
            # last 4 characters are the file's own.
            middle = "".join("0123456789abcdef"[(int(c, 16) + 7) % 16] for c in digest[28:36])
            published = digest[:28] + middle + digest[36:]
            assert published[:8] == digest[:8] and published[-4:] == digest[-4:]
            assert published != digest
            FACTS.append(f"hash-the-files: {name} real {digest}, published {published}")
        else:
            published = digest
        manifest.append(f"{published}  {name}")
    write(f"{lesson}/manifest.txt", text(manifest))
    FACTS.append(f"hash-the-files: the mismatch is {TAMPERED}")

    write(CH2 + "/08-stretch-the-store/kdf.py", KDF)
    write(CH2 + "/11-password-store/kdf.py", KDF)

    stretch = kdf_function()
    lines = []
    passwords = {}
    for name in STAFF_OLD:
        pw = password(rng)
        if name == SHARED[1]:
            # Planted: Kenji chose the same password as Joy, so their old records
            # are identical (the salts lesson's question says so).
            pw = passwords[SHARED[0]]
        passwords[name] = pw
        lines.append(f"{name}:{hashlib.sha256(pw.encode()).hexdigest()}")
        FACTS.append(f"password-store: {name} (old) {pw}")
    for name in STAFF_NEW:
        pw = password(rng)
        salt = rng.hex(32)
        lines.append(f"{name}:pbkdf2$10000${salt}${stretch(pw, salt, 10000).hex()}")
        FACTS.append(f"password-store: {name} (new) {pw}")
    write(CH2 + "/11-password-store/store.txt", text(lines))


CHAPTERS = [part1_hashes]


def main(argv):
    for chapter in CHAPTERS:
        chapter()
    if "--facts" in argv:
        print("\n".join(FACTS))
        return 0
    drift = []
    for rel, body in sorted(FILES.items()):
        path = os.path.join(ROOT, rel)
        try:
            with open(path, encoding="utf-8", newline="") as f:
                same = f.read() == body
        except FileNotFoundError:
            same = False
        if same:
            continue
        if "--check" in argv:
            drift.append(rel)
        else:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(body)
            print(f"wrote {rel}")
    if drift:
        print("these files differ from the generator's output:\n  " + "\n  ".join(drift))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
