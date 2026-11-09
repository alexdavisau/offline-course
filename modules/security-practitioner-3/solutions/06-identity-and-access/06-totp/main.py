import hashlib
import hmac
import struct

# RFC 6238's published test secret for HMAC-SHA1: the ASCII text
# 12345678901234567890. A test value: real secrets never go in code.
secret = b"12345678901234567890"


def totp(key, t):
    """The 8-digit TOTP code for the secret key at Unix time t."""
    step = t // 30  # 1. your line: the time step for t
    counter = struct.pack(">Q", step)
    mac = hmac.new(key, counter, hashlib.sha1).digest()  # 2. your line
    offset = mac[-1] & 0x0F
    part = struct.unpack(">I", mac[offset:offset + 4])[0]
    code = part & 0x7FFFFFFF
    return str(code % 10 ** 8).zfill(8)


print(totp(secret, 59))
