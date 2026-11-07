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
- For the toy key exchange and signatures: whether a file uses the ** operator
  or pow without its third argument, which names an assignment reads, the whole numbers in a printed line, and
  running main.py with values swapped while keeping both what it printed and
  its variables.
"""

import ast
import hashlib
import hmac
import os
import sys

import checkkit

KDF_MESSAGE = (
    "the course's Python has no hashlib.pbkdf2_hmac (or scrypt), so the check "
    "can't use it, even if Run worked in your own Python. Use kdf.pbkdf2_sha256 "
    "from kdf.py instead, as the Concept shows"
)
KDF_FILE_MESSAGE = (
    "kdf.py now calls hashlib.pbkdf2_hmac (or scrypt), which the course's Python "
    "doesn't have, so the check can't use it, even if Run worked in your own Python. "
    "Put kdf.py back as it came: its plain-Python version does the same job"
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
    # Private checkkit call, kept on purpose: tests/lib_copies.rs
    # (checkkit_is_identical_in_every_copy) pins every checkkit.py copy, so a
    # change to it is made, and checked against this file, everywhere at once.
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


_DIGEST_CALLS = ("hexdigest", "hex", "digest", "pbkdf2_sha256")
_TAG_LIKE = ("tag", "digest", "hash", "record", "stored", "expected")


def _is_numeric(node):
    """A side that is plainly a number: a numeric literal, len(...) or int(...), or arithmetic."""
    if isinstance(node, ast.Constant):
        return isinstance(node.value, (int, float)) and not isinstance(node.value, bool)
    if isinstance(node, ast.BinOp) or isinstance(node, ast.UnaryOp):
        return True
    return isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in ("len", "int")


def _digest_names(t):
    """Names that hold a hash or a tag: named like one (tag, digest, hash, record,
    stored, expected), or assigned from a digest call (.hexdigest(), .hex(),
    .digest(), kdf.pbkdf2_sha256) or from another such name (parts = record.split("$"))."""
    names = set()
    for n in ast.walk(t):
        for name in [n.id] if isinstance(n, ast.Name) else [a.arg for a in n.args.args] if isinstance(n, ast.FunctionDef) else []:
            if name != "hashlib" and any(w in name.lower() for w in _TAG_LIKE):
                names.add(name)
    assigns = [n for n in ast.walk(t) if isinstance(n, ast.Assign)]
    changed = True
    while changed:
        changed = False
        for a in assigns:
            if not _is_numeric(a.value) and _digest_like(a.value, names):
                for target in a.targets:
                    for n in ast.walk(target):
                        if isinstance(n, ast.Name) and n.id not in names:
                            names.add(n.id)
                            changed = True
    return names


def _digest_like(node, names):
    for n in ast.walk(node):
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr in _DIGEST_CALLS:
            return True
        if isinstance(n, ast.Name) and n.id in names:
            return True
    return False


def compares_values(path):
    """True if an == or != compares a hash or a tag: one side is digest-like (a
    .hexdigest(), .hex() or .digest() call, kdf's result, or a name holding a
    hash, a tag, a record or a part of one) and neither side is a constant or
    plainly a number. `parts[0] == "pbkdf2"`, `len(tags) != 3` and
    `int(parts[1]) < 10000` are fine; `digest == parts[3]` isn't."""
    t = tree(path)
    names = _digest_names(t)
    for n in ast.walk(t):
        if isinstance(n, ast.Compare):
            sides = [n.left] + list(n.comparators)
            for op, a, b in zip(n.ops, sides, sides[1:]):
                if not isinstance(op, (ast.Eq, ast.NotEq)):
                    continue
                if isinstance(a, ast.Constant) or isinstance(b, ast.Constant) or _is_numeric(a) or _is_numeric(b):
                    continue
                if _digest_like(a, names) or _digest_like(b, names):
                    return True
    return False


def uses_random(path):
    """True if the file imports the random module (secrets, not random, for salts)."""
    return "random" in imported_modules(path)


RANDOM_MESSAGE = (
    "make the salt with secrets (secrets.token_hex(16)), not random: anyone who "
    "sees enough of random's output (624 of its 32-bit numbers) can work out "
    "every number that follows"
)


def kdf_guard(path):
    """Fail with KDF_MESSAGE if main.py (or the kdf.py beside it) uses pbkdf2_hmac
    or scrypt, and from now on
    turn any fail line that names them (a crash in the sandbox) into it too."""
    real_report = checkkit.report

    def report(failures):
        real_report([KDF_MESSAGE if f != KDF_FILE_MESSAGE and any(k in f for k in _KDF_NAMES) else f for f in failures])

    checkkit.report = report
    if any(uses_name(path, k) for k in _KDF_NAMES):
        # Private checkkit call, kept on purpose: tests/lib_copies.rs
        # (checkkit_is_identical_in_every_copy) pins every checkkit.py copy, so a
        # change to it is made, and checked against this file, everywhere at once.
        checkkit._stop(KDF_MESSAGE)
    kdf = os.path.join(os.path.dirname(path), "kdf.py")
    if os.path.exists(kdf) and any(uses_name(kdf, k) for k in _KDF_NAMES):
        # Private checkkit call, pinned by checkkit_is_identical_in_every_copy
        # (tests/lib_copies.rs), as above.
        checkkit._stop(KDF_FILE_MESSAGE)


def work_path(name="main.py"):
    """The learner's file, with the working copy on sys.path so `import kdf` in it
    finds their kdf.py when the check loads main.py."""
    work = os.environ["WORK_DIR"]
    if work not in sys.path:
        sys.path.append(work)
    return os.path.join(work, name)


def uses_power_operator(path):
    """True if the file uses ** anywhere (a ** b, or a **= b)."""
    for n in ast.walk(tree(path)):
        if isinstance(n, (ast.BinOp, ast.AugAssign)) and isinstance(n.op, ast.Pow):
            return True
    return False


def assigned_names(path, target):
    """Every name read in the expressions assigned to `target` at any depth,
    e.g. {"pow", "hollin_public", "larkspur_secret", "p"}."""
    names = set()
    for n in ast.walk(tree(path)):
        if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == target for t in n.targets):
            names.update(m.id for m in ast.walk(n.value) if isinstance(m, ast.Name))
    return names


def run_and_load(path, values, label):
    """Run main.py with top-level values swapped and give back (module, printed):
    its variables and what it printed. Uses checkkit's public load_with and
    run_with, so the file runs twice; each run is a fresh copy of the values."""
    return checkkit.load_with(path, values, label), checkkit.run_with(path, values, label)


def pow_without_modulus(path):
    """True if the file calls pow with anything but three arguments: pow(b, e)
    then % builds the whole power first, as ** does."""
    for n in ast.walk(tree(path)):
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "pow":
            if len(n.args) != 3 or n.keywords:
                return True
    return False


def whole_numbers(line):
    """The whole numbers in a printed line, in order: "shared key: 2" gives [2]."""
    out, digits = [], ""
    for ch in line + " ":
        if ch in "0123456789":
            digits += ch
        elif digits:
            out.append(int(digits))
            digits = ""
    return out
