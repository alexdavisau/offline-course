import csv

filename = "members.csv"

with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames

# Write whole_range(records, column) and not_whole(records, column) here.


for column in columns:
    print(column, whole_range(records, column), not_whole(records, column))
