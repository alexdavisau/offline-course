import hashlib
import secrets

import kdf


def make_record(password):
    """Give back a record for a new password."""
    salt = secrets.token_hex(16)
    digest = kdf.pbkdf2_sha256(password, salt, 10000).hex()
    return "pbkdf2$10000$" + salt + "$" + digest


def check(password, record):
    """Give back True if password matches record, otherwise False."""
    parts = record.split("$")
    iterations = int(parts[1])
    salt = parts[2]
    digest = kdf.pbkdf2_sha256(password, salt, iterations).hex()
    return digest == parts[3]


# Try them out: press Run.
record = make_record("marble-quarry-17")
print(record)
print(check("marble-quarry-17", record))
print(check("marble-quarry-71", record))
