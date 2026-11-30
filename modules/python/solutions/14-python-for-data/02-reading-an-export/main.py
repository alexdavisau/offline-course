import csv

filename = "members.csv"

# Import csv at the top, then make columns, records, count and names.
with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames
count = len(records)
names = []
for record in records:
    names.append(record["name"])

print(columns)
print(count, names)
