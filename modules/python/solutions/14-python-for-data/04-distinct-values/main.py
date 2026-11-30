import csv
from collections import Counter

filename = "members.csv"

with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames

# Write distinct(records, column) and repeated(records, column) here.
def present(records, column):
    return [record[column] for record in records if record[column].strip() != ""]


def distinct(records, column):
    return len(set(present(records, column)))


def repeated(records, column):
    counts = Counter(present(records, column))
    return sorted(value for value, count in counts.items() if count > 1)


for column in columns:
    print(column, distinct(records, column), repeated(records, column))
