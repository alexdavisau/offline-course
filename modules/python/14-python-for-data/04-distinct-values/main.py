import csv

filename = "members.csv"

with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames

# Write distinct(records, column) and repeated(records, column) here.


for column in columns:
    print(column, distinct(records, column), repeated(records, column))
