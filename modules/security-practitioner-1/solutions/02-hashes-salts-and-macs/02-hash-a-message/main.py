import hashlib

message = "release pallet 4471 to bay 3"

# Print the SHA-256 of message, as 64 hex characters.
print(hashlib.sha256(message.encode()).hexdigest())
