"""password-store: one goal of the project, named by the first argument.

login(password, record) is called on records made here: old ones (a plain SHA-256
in hex) and new ones (pbkdf2$<iterations>$<salt>$<hash>). The expected hashes come
from cryptocheck's own PBKDF2, never the learner's kdf.py. Any use of
hashlib.pbkdf2_hmac or scrypt fails every goal with cryptocheck.KDF_MESSAGE.
"""

import ast
import hashlib
import os
import re
import sys
import types

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import cryptocheck as cc  # noqa: E402

path = cc.work_path()
goal = sys.argv[1]
OLD = ["willow-saffron-12", "orbit-granite-90", "falcon-ember-33"]
# (password, iterations, salt, hash): the hashes are PBKDF2-HMAC-SHA256 worked out
# once, written in so the goals spend their time on the learner's code.
NEW = [
    ("quarry-juniper-27", 10000, "8c1f4b2a9d3e7f6051a2b3c4d5e6f708", "dd034cb766a86b0489c96a493963ee79b53951be9528422f53cabf316ac7f309"),
    ("marble-kestrel-64", 2000, "0f1e2d3c4b5a69788796a5b4c3d2e1f0", "3c1311309392bfbf348c393264ae103cad6aadd2623da0d7ece34357611edea5"),
    ("copper-tundra-15", 1000, "aa55aa55aa55aa55aa55aa55aa55aa55", "966b9a028c1c613c214d2a1f160df3731f60308bc196e751c0b636f866a3eb95"),
]
# A stretched record at any count; the count must be at least 10,000 (more is fine).
STRETCHED = re.compile(r"pbkdf2\$([1-9][0-9]*)\$[0-9a-f]{32}\$[0-9a-f]{64}")
MIN_ITERATIONS = 10000
# The most the check can verify in its time. Each goal loads main.py, whose demo
# lines upgrade Ben's record, and the goals call login and work hashes out
# again: about eight hashes at the learner's count across the goals ("old" uses
# a quick stand-in for kdf.py), which share 20 s in the sandbox (about 0.17 s
# per 10,000 iterations, warm, with the sandbox to itself).
MAX_ITERATIONS = 20000
TOO_MANY = (
    "this check can only verify up to 20000 iterations in its time, so use a count "
    "from 10000 to 20000 (a real server picks the highest count its own hardware "
    "can afford)"
)


def big_number(path):
    """The first whole number in main.py over MAX_ITERATIONS, else None."""
    for n in ast.walk(cc.tree(path)):
        if isinstance(n, ast.Constant) and type(n.value) is int and n.value > MAX_ITERATIONS:
            return n.value
    return None


def old_record(password):
    return cc.sha256_hex(password)


def new_record(password, iterations, salt, digest):
    return f"pbkdf2${iterations}${salt}${digest}"


def shape():
    params = checkkit.function_params(path, "login")
    if params is None:
        return "define login with def, at the left edge of main.py"
    if [p for p, _ in params] != ["password", "record"]:
        return "login should take two parameters: password, then record"
    return None


def login(m, password, record, what):
    value, _ = checkkit.call(m, "login", (password, record), label=f"with {what}")
    return value


def verifies(record, password):
    count, salt, digest = record.split("$")[1:]
    return digest == cc.pbkdf2_sha256(password, salt, int(count)).hex()


def count_of(record):
    """The iteration count of a well-formed stretched record, else None."""
    match = STRETCHED.fullmatch(record) if isinstance(record, str) else None
    return int(match.group(1)) if match else None


def quick_kdf():
    """A stand-in for kdf.py with the same function: 32 bytes from the inputs, at once."""

    def pbkdf2_sha256(password, salt, iterations):
        if iterations < 1:
            raise ValueError("iterations must be at least 1")
        return hashlib.sha256(repr((password, salt, iterations)).encode()).digest()

    stand_in = types.ModuleType("kdf")
    stand_in.pbkdf2_sha256 = pbkdf2_sha256
    return stand_in


def run():
    msg = shape()
    if msg:
        return msg
    big = big_number(path)
    if big is not None:
        return f"main.py uses the number {big}: {TOO_MANY}"
    if goal == "safe":
        if not cc.calls(path, "compare_digest"):
            return "compare each hash with hmac.compare_digest, not =="
        if cc.compares_values(path):
            return "a hash is still compared with == or !=: use hmac.compare_digest for every comparison"
        return None
    if goal == "old":
        # This goal only asks whether the right password gets in, so the new
        # record an upgrade makes isn't judged here ("upgrade" judges it).
        # A quick stand-in for kdf.py keeps this goal from stretching at the
        # learner's count, so the goals fit their shared time on a busy server.
        sys.modules["kdf"] = quick_kdf()
    m = checkkit.load_module(path)
    if goal == "old":
        for pw in OLD:
            if login(m, pw, old_record(pw), "the right password on an old record") is None:
                return "login gave back None for the right password on an old record (a plain SHA-256 in hex): hash the password and compare"
        return None
    if goal == "upgrade":
        if cc.uses_random(path):
            return cc.RANDOM_MESSAGE
        seen = []
        for pw in OLD[:1] * 2:
            got = login(m, pw, old_record(pw), "the right password on an old record")
            if got is None:
                return "login gave back None for the right password on an old record, so there's nothing to upgrade yet"
            count = count_of(got)
            if count is None:
                if got == old_record(pw):
                    return "login gave back the old record unchanged: make a new stretched record from the password and give that back"
                return f"login gave back {got!r} for an old record: it should be a new record, pbkdf2$10000$salt$hash (salt 32 hex, hash 64 hex)"
            if count < MIN_ITERATIONS:
                return f"the new record uses {count} iterations: use at least 10000"
            if count > MAX_ITERATIONS:
                return f"the new record uses {count} iterations: {TOO_MANY}"
            if not verifies(got, pw):
                return "the new record's hash isn't kdf.pbkdf2_sha256(password, salt, iterations) in hex, with the salt's text as it is"
            seen.append(got)
        if seen[0] == seen[1]:
            return "two upgrades of the same old record gave the same new record: make a fresh salt for every record"
        return None
    if goal == "new":
        for pw, iterations, salt, digest in NEW:
            record = new_record(pw, iterations, salt, digest)
            got = login(m, pw, record, f"the right password on a new record ({iterations} iterations)")
            if got is None:
                return f"login refused the right password on a new record made with {iterations} iterations: read the iterations and the salt from the record"
            if got == record:
                continue
            # Upgrading a record to more iterations than it has is fine too.
            count = count_of(got)
            if count is not None and count > MAX_ITERATIONS:
                return f"login upgraded a new record to {count} iterations: {TOO_MANY}"
            if count is None or count <= iterations or count < MIN_ITERATIONS or not verifies(got, pw):
                return f"login changed a new record ({iterations} iterations) on a right password: give back the same record, unchanged (or a valid upgrade to more iterations)"
        return None
    if goal == "wrong":
        # Refusing everything would pass the cases below, so the right password must
        # get in first, on an old record and on a new one.
        if login(m, OLD[0], old_record(OLD[0]), "the right password on an old record") is None or login(
            m, NEW[2][0], new_record(*NEW[2]), "the right password on a new record"
        ) is None:
            return "login refuses every password so far, even the right one: this goal is checked once the right password gets in, on old and new records"
        cases = [(OLD[0].upper(), old_record(OLD[0]), "an old"), ("", old_record(OLD[1]), "an old")]
        cases += [(OLD[2], old_record(OLD[0]), "an old")]
        cases += [(new[0].upper(), new_record(*new), "a new") for new in NEW[1:]]
        cases += [("", new_record(*NEW[2]), "a new")]
        for guess, record, kind in cases:
            got = login(m, guess, record, f"a wrong password on {kind} record")
            if got is False:
                return f"login gave back False for a wrong password on {kind} record: give back None"
            if got is not None:
                return f"login let a wrong password in on {kind} record: it should give back None"
        return None
    return f"unknown goal {goal!r}"


cc.kdf_guard(path)
msg = run()
checkkit.report([msg] if msg else [])
