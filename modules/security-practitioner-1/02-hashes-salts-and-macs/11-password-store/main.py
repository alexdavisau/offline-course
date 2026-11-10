# Project: upgrade the password store. The lesson has the brief.
import hashlib
import hmac
import secrets

import kdf


def login(password, record):
    """Check password against one stored record, old or new.

    Give back None if the password is wrong. If it's right, give back
    the record to keep: a new stretched record in place of an old one,
    or a new record unchanged.
    """


# Try two logins from store.txt, where each line is name:record.
lines = open("store.txt").read().splitlines()
ben = lines[0].split(":")[1]  # an old record
sam = lines[6].split(":")[1]  # a new record
print(login("tundra-meadow-72", ben))
print(login("ember-orbit-59", sam))
