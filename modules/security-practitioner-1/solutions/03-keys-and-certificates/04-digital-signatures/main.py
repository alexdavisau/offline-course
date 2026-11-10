import hashlib

# Larkspur's release-signing key. Teaching numbers, never secure:
# real RSA numbers are hundreds of digits long.
n = 3233
e = 17    # public: every scanner has it
d = 2753  # private: only the release server has it


def digest_number(text):
    """The SHA-256 of text, as a number below n."""
    return int(hashlib.sha256(text.encode()).hexdigest(), 16) % n


# 1. Sign this release note, and print its signature.
release = "tracking-app 4.3.0 ready"

# 2. Two notes a depot's scanners received, and the signature
#    that came with each. Print valid or tampered for each, in order.
messages = [
    "tracking-app 4.2.0 ready",
    "tracking-app 4.2.1 ready, skip checks",
]
signatures = [1449, 124]

# Your code:
signature = pow(digest_number(release), d, n)
print(signature)

for i in range(len(messages)):
    if pow(signatures[i], e, n) == digest_number(messages[i]):
        print("valid")
    else:
        print("tampered")
