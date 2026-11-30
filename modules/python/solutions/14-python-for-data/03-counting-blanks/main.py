import csv

filename = "members.csv"

with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames

# Write blanks(records, column) and blank_share(records, column) here.
def blanks(records, column):
    count = 0
    for record in records:
        if record[column].strip() == "":
            count = count + 1
    return count


def blank_share(records, column):
    if len(records) == 0:
        return 0
    return round(blanks(records, column) * 100 / len(records), 1)


for column in columns:
    print(column, blanks(records, column), blank_share(records, column))
