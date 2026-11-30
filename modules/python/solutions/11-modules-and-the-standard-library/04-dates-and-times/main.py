from datetime import datetime, timedelta, timezone

stamp = "2026-03-31T22:30:00+00:00"
offset_hours = 10  # the time zone to show it in: your choice

# Import what you need at the top, then make local, day and month.
zone = timezone(timedelta(hours=offset_hours))
local = datetime.fromisoformat(stamp).astimezone(zone)
day = local.strftime("%Y-%m-%d")
month = local.strftime("%Y-%m")

print(local, day, month)
