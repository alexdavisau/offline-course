# Project: a data profiler. The lesson has the brief.
import csv
import json
from collections import Counter

data_file = "members.csv"
profile_file = "profile.json"


def present(records, column):
    return [record[column] for record in records if record[column].strip() != ""]


def sort_out(values):
    numbers = []
    others = 0
    for value in values:
        try:
            numbers.append(int(value))
        except ValueError:
            others = others + 1
    return numbers, others


# 1. Read the records and the column names.
with open(data_file, encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    records = list(reader)
    columns = reader.fieldnames or []

# 2. One line per column, with a range for number columns.
profile = {}
for column in columns:
    values = present(records, column)
    numbers, others = sort_out(values)
    facts = {
        "blank": len(records) - len(values),
        "different": len(set(values)),
        "repeated": sorted(v for v, n in Counter(values).items() if n > 1),
        "not_whole": others,
        "range": [min(numbers), max(numbers)] if numbers else None,
    }
    profile[column] = facts
    line = f"{column}: {facts['blank']} blank, {facts['different']} different"
    if numbers and others == 0:
        line = line + f", {min(numbers)} to {max(numbers)}"
    print(line)

# 3. The record count.
print(f"Records: {len(records)}")

# 4. Write the profile as JSON.
with open(profile_file, "w", encoding="utf-8") as f:
    json.dump({"records": len(records), "columns": profile}, f, indent=2)
