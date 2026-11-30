import json

filename = "bills.json"

# Read the file with json.load, then make count, total and summary.
with open(filename, encoding="utf-8") as f:
    bills = json.load(f)
count = len(bills)
total = 0
for bill in bills:
    total = total + bill["cents"]
summary = json.dumps({"count": count, "total": total})

print(summary)
