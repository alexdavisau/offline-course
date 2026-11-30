import csv

filename = "orders.csv"

# Read the file with the csv module, then make count and total.
with open(filename, encoding="utf-8", newline="") as f:
    rows = list(csv.reader(f))
count = 0
total = 0
for row in rows[1:]:
    count = count + 1
    total = total + int(row[2])

print(count, total)
