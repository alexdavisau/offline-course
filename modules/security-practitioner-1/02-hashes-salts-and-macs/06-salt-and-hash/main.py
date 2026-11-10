import hashlib
import secrets


def make_record(password):
    """Give back salt$hash for a new password."""


def check(password, record):
    """Give back True if password matches record, otherwise False."""


# Try them out: press Run.
record = make_record("marble-quarry-17")
print(record)
print(check("marble-quarry-17", record))
print(check("marble-quarry-71", record))
