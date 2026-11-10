"""Key stretching for this course: PBKDF2 with HMAC-SHA256.

The course's Python has no hashlib.pbkdf2_hmac, so this file does the
same job in plain Python. It gives exactly the bytes that
hashlib.pbkdf2_hmac("sha256", password, salt, iterations) gives.
Real code uses the library (or bcrypt, scrypt or Argon2), not a copy
like this one. You don't need to change this file: import it.
"""

import hashlib
import hmac


def pbkdf2_sha256(password, salt, iterations):
    """Stretch password with salt, repeating the work iterations times.

    password and salt can be text or bytes; text is turned into UTF-8
    bytes first. Gives back 32 bytes: use .hex() on them for text.
    """
    if isinstance(password, str):
        password = password.encode()
    if isinstance(salt, str):
        salt = salt.encode()
    if iterations < 1:
        raise ValueError("iterations must be at least 1")
    keyed = hmac.new(password, digestmod=hashlib.sha256)

    def mac(data):
        h = keyed.copy()
        h.update(data)
        return h.digest()

    block = mac(salt + b"\x00\x00\x00\x01")
    result = int.from_bytes(block, "big")
    for _ in range(iterations - 1):
        block = mac(block)
        result ^= int.from_bytes(block, "big")
    return result.to_bytes(32, "big")
