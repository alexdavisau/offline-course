# Project: a monthly spending summary. The lesson has the brief.
import json
from collections import Counter
from datetime import datetime, timedelta, timezone

data_file = "spending.json"
summary_file = "summary.json"
offset_hours = 10  # the time zone to report in: your choice

# 1. Read the bills, and total each month's spending in your time zone.
with open(data_file, encoding="utf-8") as f:
    bills = json.load(f)
zone = timezone(timedelta(hours=offset_hours))
months = {}
for bill in bills:
    month = datetime.fromisoformat(bill["when"]).astimezone(zone).strftime("%Y-%m")
    months[month] = months.get(month, 0) + bill["cents"]

# 2. One line per month, oldest first.
for month in sorted(months):
    print(f"{month}: ${months[month] / 100:.2f}")

# 3. The most visited place.
place, visits = Counter(bill["place"] for bill in bills).most_common(1)[0]
print(f"Most visited: {place} ({visits} visits)")

# 4. Write the summary as JSON.
with open(summary_file, "w", encoding="utf-8") as f:
    json.dump({"offset_hours": offset_hours, "months": months, "most_visited": place}, f, indent=2)
