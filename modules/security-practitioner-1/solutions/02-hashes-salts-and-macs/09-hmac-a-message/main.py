import hashlib
import hmac

# The key Larkspur and the payroll service share. A test key: real
# keys never go in code.
key = "lsk_test_P7rW2kQ9xL4mT8vB3nF6hJ1d"

# Today's three webhook messages, and the tag that came with each.
messages = [
    "pay-run 2026-11-13 approved",
    "bank details changed: ben",
    "pay-run 2026-11-20 approved",
]
tags = [
    "6f884728628f01a997cdf686e570203ab409f04c4bdd16a51215431685f2cf14",
    "70834de2ecf7479cf6ea6e8794635d3c079f40df66d77d4bb12e662d9e73b2e4",
    "c27093dc110089d1d47f7eb46f7b99d3651602cc5446aa222b652bedbdd636f6",
]

# Your code: print valid or forged for each message, in order.
for i in range(len(messages)):
    expected = hmac.new(key.encode(), messages[i].encode(), hashlib.sha256).hexdigest()
    if hmac.compare_digest(expected, tags[i]):
        print("valid")
    else:
        print("forged")
