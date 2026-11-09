import hashlib

# breached.txt holds the SHA-1 of every password in Larkspur's breach
# list: upper-case hex, one hash per line.


def is_breached(password):
    """True if the password's SHA-1 is in breached.txt, else False."""
    digest = hashlib.sha1(password.encode("utf-8")).hexdigest().upper()
    listed = open("breached.txt").read().splitlines()
    return digest in listed


print(is_breached("Larkspur2026!"))
print(is_breached("tundra-orbit-ember-71"))
