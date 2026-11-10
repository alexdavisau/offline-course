import hashlib

# manifest.txt has one line per file: its published SHA-256, two spaces,
# then its name. These lines read it into two lists that line up:
# names[0] goes with published[0], names[1] with published[1], and so on.
names = []
published = []
for line in open("manifest.txt").read().splitlines():
    words = line.split()
    published.append(words[0])
    names.append(words[1])

# Your code: hash each file in firmware/ and print the name of the one
# whose hash doesn't match its published hash.
for i in range(len(names)):
    data = open("firmware/" + names[i], "rb").read()
    if hashlib.sha256(data).hexdigest() != published[i]:
        print(names[i])
