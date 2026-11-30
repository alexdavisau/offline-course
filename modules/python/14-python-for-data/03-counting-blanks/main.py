import csv

filename = "members.csv"

with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames

# Write blanks(records, column) and blank_share(records, column) here.


for column in columns:
    print(column, blanks(records, column), blank_share(records, column))
