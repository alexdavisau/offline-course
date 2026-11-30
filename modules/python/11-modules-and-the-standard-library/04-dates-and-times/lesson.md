+++
key = "dates-and-times"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Dates, times and time zones: datetime

## Concept

The `datetime` module's `datetime` type holds a date and a time. A timestamp written in the standard ISO form, `2026-03-31T22:30:00+00:00`, ends with its **offset**: how far its clock is from UTC, the world's reference time. `datetime.fromisoformat(text)` reads it.

The same moment has a different clock time, and sometimes a different date, in different places. `.astimezone(zone)` shows a moment in another zone. Which zone to use is **a choice** your program has to make: the user's, the shop's, UTC.

- `timezone(timedelta(hours=10))` is a fixed offset, 10 hours ahead of UTC.
- Named zones that change for daylight saving, such as `ZoneInfo("Australia/Sydney")`, come from the `zoneinfo` module. They need a time-zone database, which not every computer has (Windows needs an extra package), so these lessons use fixed offsets.

`.strftime("%Y-%m-%d")` writes a datetime as text: `%Y` the year, `%m` the month, `%d` the day.

## Example

```python
from datetime import datetime, timedelta, timezone

moment = datetime.fromisoformat("2026-06-30T20:00:00+00:00")
zone = timezone(timedelta(hours=9, minutes=30))
here = moment.astimezone(zone)
print(here.strftime("%Y-%m-%d %H:%M"))
```

Output:

```
2026-07-01 05:30
```

8 pm UTC on 30 June is already 1 July, 9½ hours ahead.

## Try it

`main.py` starts with `stamp`, a moment in UTC, and `offset_hours = 10`: the time zone to show it in. That offset is a setting for you to choose; the check tries several. Make:

1. `local`: the moment in the zone `offset_hours` ahead of UTC (a negative offset is behind it);
2. `day`: its date there, as text, `2026-04-01`;
3. `month`: its year and month there, as text, `2026-04`.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

`timedelta(hours=offset_hours)` makes the offset. Make the zone from it, then `stamp`'s datetime `.astimezone(...)` that zone.

## Check

The check runs `main.py` with other stamps and offsets (`10`, `-5`, `0` and `5.5` among them, either side of midnight and of a month's end), and `day` and `month` must be the date and the month in that zone, as text, and `local` a datetime with that offset. No message shows a right value.
