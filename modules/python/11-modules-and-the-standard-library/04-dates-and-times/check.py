import os
import sys
from datetime import datetime, timedelta, timezone

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

CASES = [
    ("2026-03-31T22:30:00+00:00", 10),
    ("2026-03-31T22:30:00+00:00", -5),
    ("2026-03-01T03:00:00+00:00", -5),
    ("2026-12-31T23:59:00+00:00", 0),
    ("2026-07-15T19:00:00+00:00", 5.5),
    ("2026-02-28T13:45:00+00:00", 11),
]

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for stamp, offset in CASES:
    label = f"with stamp = {stamp!r} and offset_hours = {offset}"
    m = checkkit.load_with(path, {"stamp": stamp, "offset_hours": offset}, label)
    here = datetime.fromisoformat(stamp).astimezone(timezone(timedelta(hours=offset)))
    fails = checkkit.expect_values(m, {"day": here.strftime("%Y-%m-%d"), "month": here.strftime("%Y-%m")})
    if not fails:
        local = getattr(m, "local", None)
        if not isinstance(local, datetime):
            fails = [f"local should be a datetime, but it's {local!r}"]
        elif local.utcoffset() != timedelta(hours=offset):
            fails = [f"local's offset is {local.utcoffset()}, which isn't offset_hours from UTC — use astimezone with that zone"]
        elif local != here:
            fails = ["local isn't the same moment as stamp: astimezone changes the clock, not the moment"]
    if fails:
        fails = [f"{label}, {fails[0]}"] if not fails[0].startswith("with ") else fails
        break
checkkit.report(fails)
