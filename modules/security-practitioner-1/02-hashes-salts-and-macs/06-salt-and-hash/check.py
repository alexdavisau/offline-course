"""salt-and-hash: make_record gives salt$hash with a fresh secrets salt; check reads
the salt back from the record.

The record's hash must be SHA-256 of salt + password; two records for one password
differ; random isn't imported; check is True for the right password and False for a
wrong one, on its own records and on two records made here with fixed salts.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import cryptocheck as cc  # noqa: E402

path = cc.work_path()
SHAPES = {"make_record": ["password"], "check": ["password", "record"]}
# (password, salt) for the records made here.
FIXED = [("ember-orbit-21", "00112233445566778899aabbccddeeff"), ("tundra-falcon-64", "f0e1d2c3b4a5968778695a4b3c2d1e0f")]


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
        return f"make_record({password!r}) gave back {record!r}: give back the record as text, salt$hash"
    parts = record.split("$")
    if len(parts) != 2:
        return f"make_record({password!r}) gave back {record!r}: a record is the salt, one $, then the hash"
    salt, digest = parts
    if not cc.is_hex(salt, len(salt)) or len(salt) != 32:
        return f"make_record's salt should be 32 hex characters: secrets.token_hex(16) makes one"
    if not cc.is_hex(digest, 64):
        return "make_record's hash should be a SHA-256 as 64 hex characters (.hexdigest())"
    if digest == cc.sha256_hex(salt + password):
        return None
    if digest == cc.sha256_hex(password):
        return "make_record's hash is of the password alone: hash the salt followed by the password"
    if digest == cc.sha256_hex(password + salt):
        return "make_record hashes the password then the salt: hash salt + password, the way check will read it"
    return "make_record's hash isn't the SHA-256 of salt + password, encoded"


def check_problem(m, password, record, want, where):
    value, _ = checkkit.call(m, "check", (password, record))
    if value is want:
        return None
    if value is None:
        return f"check gave back None {where}: end it with return and True or False"
    if not isinstance(value, bool):
        return f"check gave back {value!r} {where}: give back True or False"
    if want:
        return f"check said False for the right password {where}: hash the password with the salt from the record"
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
    msg = record_problem(second, pw)
    if msg:
        return msg
    for password, want in [(pw, True), ("granite-willow-36", False), ("", False)]:
        msg = check_problem(m, password, first, want, "on a record from make_record")
        if msg:
            return msg
    for password, salt in FIXED:
        record = salt + "$" + cc.sha256_hex(salt + password)
        for guess, want in [(password, True), (password.upper(), False)]:
            msg = check_problem(m, guess, record, want, f"on the record {salt[:8]}…${cc.sha256_hex(salt + password)[-4:]}")
            if msg:
                return msg
    return None


msg = run()
checkkit.report([msg] if msg else [])
