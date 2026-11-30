import csv

filename = "members.csv"

with open(filename, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames

# Write whole_range(records, column) and not_whole(records, column) here.
def sort_out(records, column):
    """The column's whole numbers, as ints, and how many other values it has, blanks left out."""
    numbers = []
    others = 0
    for record in records:
        value = record[column]
        if value.strip() == "":
            continue
        try:
            numbers.append(int(value))
        except ValueError:
            others = others + 1
    return numbers, others


def whole_range(records, column):
    numbers, others = sort_out(records, column)
    if not numbers:
        return None
    return (min(numbers), max(numbers))


def not_whole(records, column):
    numbers, others = sort_out(records, column)
    return others


for column in columns:
    print(column, whole_range(records, column), not_whole(records, column))
