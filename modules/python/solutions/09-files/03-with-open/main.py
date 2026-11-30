filename = "visits.txt"

# Use a with block to read the file into places, then make count.
places = []
with open(filename, encoding="utf-8") as f:
    for line in f:
        places.append(line.strip())
count = len(places)

print(count, places)
