import hashlib
import os

changed = []
for line in open("custody.txt").read().splitlines():
    if not line.strip():
        continue
    parts = line.split(maxsplit=2)
    recorded = parts[0].lower()
    name = parts[2].strip()
    if not os.path.isfile(name):
        changed.append(name)
        continue
    data = open(name, "rb").read()
    if hashlib.sha256(data).hexdigest() != recorded:
        changed.append(name)

if changed:
    for name in changed:
        print(name)
else:
    print("all match")
