"""stretch-the-store: make_record gives pbkdf2$10000$salt$hash; check reads the
iterations and the salt back from the record.

The expected hashes come from cryptocheck's own PBKDF2, never the learner's kdf.py.
Any use of hashlib.pbkdf2_hmac or scrypt fails with cryptocheck.KDF_MESSAGE.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import cryptocheck as cc  # noqa: E402

path = cc.work_path()
SHAPES = {"make_record": ["password"], "check": ["password", "record"]}
# (password, iterations, salt) for the records made here: older counts than 10,000.
FIXED = [("ember-orbit-21", 1000, "00112233445566778899aabbccddeeff"), ("tundra-falcon-64", 3000, "f0e1d2c3b4a5968778695a4b3c2d1e0f")]


def shape():
    for name, want in SHAPES.items():
        params = checkkit.function_params(path, name)
        if params is None:
            return f"define {name} with def, at the left edge of main.py"
        if [p for p, _ in params] != want:
            return f"{name} should take {len(want)} parameter{'s' if len(want) > 1 else ''}: {', '.join(want)}"
    return None


def record_problem(record, password):
    if not isinstance(record, str):
        return f"make_record({password!r}) gave back {record!r}: give back the record as text"
    parts = record.split("$")
    if len(parts) == 2:
        return "make_record still gives back salt$hash: a stretched record is pbkdf2$10000$salt$hash"
    if len(parts) != 4 or parts[0] != "pbkdf2":
        return "make_record's record should have four parts with $ between them: pbkdf2$10000$salt$hash"
    word, count, salt, digest = parts
    if count != "10000":
        return f"make_record's record says {count!r} iterations: stretch with 10000, and write that count in the record"
    if not cc.is_hex(salt, 32):
        return "make_record's salt should be 32 hex characters: secrets.token_hex(16) makes one"
    if not cc.is_hex(digest, 64):
        return "make_record's hash should be 64 hex characters: use .hex() on the bytes kdf gives back"
    if digest == cc.pbkdf2_sha256(password, salt, 10000).hex():
        return None
    if digest == cc.sha256_hex(salt + password):
        return "make_record's hash is still a single SHA-256: stretch with kdf.pbkdf2_sha256(password, salt, 10000)"
    if digest == cc.pbkdf2_sha256(password, bytes.fromhex(salt), 10000).hex():
        return "make_record passes the salt as bytes.fromhex(salt): pass the salt's text as it is, the way check will"
    return "make_record's hash isn't kdf.pbkdf2_sha256(password, salt, 10000) in hex"


def check_problem(m, password, record, want, where):
    value, _ = checkkit.call(m, "check", (password, record))
    if value is want:
        return None
    if value is None:
        return f"check gave back None {where}: end it with return and True or False"
    if not isinstance(value, bool):
        return f"check gave back {value!r} {where}: give back True or False"
    if want:
        return f"check said False for the right password {where}: read the iterations and the salt from the record"
    return f"check said True for a wrong password {where}"


def run():
    msg = shape()
    if msg:
        return msg
    if cc.uses_random(path):
        return cc.RANDOM_MESSAGE
    m = checkkit.load_module(path)
    pw = "granite-willow-35"
    first, _ = checkkit.call(m, "make_record", (pw,))
    msg = record_problem(first, pw)
    if msg:
        return msg
    second, _ = checkkit.call(m, "make_record", (pw,))
    if second == first:
        return "make_record gave the same record twice for one password: make a new salt for every record"
    for password, want in [(pw, True), ("granite-willow-36", False)]:
        msg = check_problem(m, password, first, want, "on a record from make_record")
        if msg:
            return msg
    for password, iterations, salt in FIXED:
        record = f"pbkdf2${iterations}${salt}${cc.pbkdf2_sha256(password, salt, iterations).hex()}"
        for guess, want in [(password, True), (password.upper(), False)]:
            msg = check_problem(m, guess, record, want, f"on a record made with {iterations} iterations")
            if msg:
                return msg
    return None


cc.kdf_guard(path)
msg = run()
checkkit.report([msg] if msg else [])
