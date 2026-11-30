filename = "notes.txt"

# Open the file, read it, close it, then make count and first.
f = open(filename, encoding="utf-8")
text = f.read()
f.close()
lines = text.splitlines()
count = len(lines)
first = lines[0]

print(count, first)
