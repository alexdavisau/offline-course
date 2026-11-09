import hashlib
import os

# custody.txt has one line per evidence file: its SHA-256 at
# collection, its size in bytes, and its name.
# Print the name of each file that has changed since, in
# custody.txt's order, or all match if none has.
