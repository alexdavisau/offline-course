"""What the cryptography lessons' checks share. Standard library only.

- pbkdf2_sha256: the check's own PBKDF2-HMAC-SHA256, the same bytes as
  hashlib.pbkdf2_hmac("sha256", ...), which the sandbox's Python lacks. A check
  never imports the learner's kdf.py to work out an expected value.
- No-OpenSSL guard: the sandbox's Python has no hashlib.pbkdf2_hmac or
  hashlib.scrypt (they come from OpenSSL). A learner's Run in the local app uses
  their own Python, where both exist, so code that calls them runs there and
  fails only in the check. kdf_guard() turns any such use, seen in the code or in
  a crash message, into one friendly line pointing at kdf.py, natively and in
  the sandbox alike.
- AST helpers for the "how" goals: which modules a file imports, whether it
  calls a function, and whether it compares two worked-out values with == or !=.
"""

import ast
import hashlib
import hmac
import os
import sys

import checkkit

KDF_MESSAGE = (
    "the course's Python has no hashlib.pbkdf2_hmac (or scrypt): it worked when "
    "you pressed Run because your own Python has it, but the check can't use it. "
    "Use kdf.pbkdf2_sha256 from kdf.py instead, as the Concept shows"
)
_KDF_NAMES = ("pbkdf2_hmac", "scrypt")


def pbkdf2_sha256(password, salt, iterations):
    """PBKDF2-HMAC-SHA256, 32 bytes. Text is turned into UTF-8 bytes first."""
    if isinstance(password, str):
        password = password.encode()
    if isinstance(salt, str):
        salt = salt.encode()
    keyed = hmac.new(password, digestmod=hashlib.sha256)

    def mac(data):
        h = keyed.copy()
        h.update(data)
        return h.digest()

    block = mac(salt + b"\x00\x00\x00\x01")
    result = int.from_bytes(block, "big")
    for _ in range(iterations - 1):
        block = mac(block)
        result ^= int.from_bytes(block, "big")
    return result.to_bytes(32, "big")


def sha256_hex(text):
    return hashlib.sha256(text.encode()).hexdigest()


def is_hex(text, length):
    return isinstance(text, str) and len(text) == length and all(c in "0123456789abcdef" for c in text)


def tree(path):
    """The learner's file as an ast tree (fail-closed, as checkkit's helpers are)."""
    return checkkit._parse(path)


def imported_modules(path):
    """Every module name the file imports, at any depth: `import a.b` gives a and a.b."""
    names = set()
    for n in ast.walk(tree(path)):
        if isinstance(n, ast.Import):
            for alias in n.names:
                parts = alias.name.split(".")
                names.update(".".join(parts[: i + 1]) for i in range(len(parts)))
        elif isinstance(n, ast.ImportFrom) and n.module:
            names.add(n.module)
    return names


def uses_name(path, name):
    """True if `name` appears in the file as a name, an attribute (x.name) or an
    imported name (from m import name)."""
    for n in ast.walk(tree(path)):
        if isinstance(n, ast.Name) and n.id == name:
            return True
        if isinstance(n, ast.Attribute) and n.attr == name:
            return True
        if isinstance(n, ast.ImportFrom) and any(a.name == name for a in n.names):
            return True
    return False


def calls(path, name):
    """True if the file calls name(...) or something.name(...) anywhere."""
    for n in ast.walk(tree(path)):
        if isinstance(n, ast.Call):
            f = n.func
            if (isinstance(f, ast.Name) and f.id == name) or (isinstance(f, ast.Attribute) and f.attr == name):
                return True
    return False


def compares_values(path):
    """True if an == or != compares two worked-out values: neither side is a plain
    constant (a string, a number, None). `parts[0] == "pbkdf2"` and `len(x) != 64`
    are fine; `digest == tag` isn't."""
    for n in ast.walk(tree(path)):
        if isinstance(n, ast.Compare):
            sides = [n.left] + list(n.comparators)
            for op, a, b in zip(n.ops, sides, sides[1:]):
                if isinstance(op, (ast.Eq, ast.NotEq)) and not (
                    isinstance(a, ast.Constant) or isinstance(b, ast.Constant)
                ):
                    return True
    return False


def uses_random(path):
    """True if the file imports the random module (secrets, not random, for salts)."""
    return "random" in imported_modules(path)


RANDOM_MESSAGE = (
    "make the salt with secrets (secrets.token_hex(16)), not random: random's "
    "numbers can be worked out by anyone who sees a few of them"
)


def kdf_guard(path):
    """Fail with KDF_MESSAGE if main.py uses pbkdf2_hmac or scrypt, and from now on
    turn any fail line that names them (a crash in the sandbox) into it too."""
    real_report = checkkit.report

    def report(failures):
        real_report([KDF_MESSAGE if any(k in f for k in _KDF_NAMES) else f for f in failures])

    checkkit.report = report
    if any(uses_name(path, k) for k in _KDF_NAMES):
        checkkit._stop(KDF_MESSAGE)


def work_path(name="main.py"):
    """The learner's file, with the working copy on sys.path so `import kdf` in it
    finds their kdf.py when the check loads main.py."""
    work = os.environ["WORK_DIR"]
    if work not in sys.path:
        sys.path.append(work)
    return os.path.join(work, name)
