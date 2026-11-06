import hashlib
import secrets

import kdf


def make_record(password):
    """Give back a record for a new password."""
    # Salted, but not stretched yet: SHA-256 runs once.
    salt = secrets.token_hex(16)
    digest = hashlib.sha256((salt + password).encode()).hexdigest()
    return salt + "$" + digest


def check(password, record):
    """Give back True if password matches record, otherwise False."""
    parts = record.split("$")
    salt = parts[0]
    digest = hashlib.sha256((salt + password).encode()).hexdigest()
    return digest == parts[1]


# Try them out: press Run.
record = make_record("marble-quarry-17")
print(record)
print(check("marble-quarry-17", record))
print(check("marble-quarry-71", record))
