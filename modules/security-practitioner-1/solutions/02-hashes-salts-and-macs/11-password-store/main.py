# Project: upgrade the password store. The lesson has the brief.
import hashlib
import hmac
import secrets

import kdf


def make_record(password):
    """A new stretched record: pbkdf2$10000$salt$hash."""
    salt = secrets.token_hex(16)
    digest = kdf.pbkdf2_sha256(password, salt, 10000).hex()
    return "pbkdf2$10000$" + salt + "$" + digest


def login(password, record):
    """Check password against one stored record, old or new.

    Give back None if the password is wrong. If it's right, give back
    the record to keep: a new stretched record in place of an old one,
    or a new record unchanged.
    """
    parts = record.split("$")
    if len(parts) == 1:
        # Old: a plain SHA-256. Rehash at login when it matches.
        digest = hashlib.sha256(password.encode()).hexdigest()
        if hmac.compare_digest(digest, record):
            return make_record(password)
        return None
    iterations = int(parts[1])
    digest = kdf.pbkdf2_sha256(password, parts[2], iterations).hex()
    if hmac.compare_digest(digest, parts[3]):
        return record
    return None


# Try two logins from store.txt, where each line is name:record.
lines = open("store.txt").read().splitlines()
ben = lines[0].split(":")[1]  # an old record
sam = lines[6].split(":")[1]  # a new record
print(login("tundra-meadow-72", ben))
print(login("ember-orbit-59", sam))
