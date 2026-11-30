import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for line, extras in [
    ("Mocha,550,2", ["oat milk", "extra shot"]),
    ("Long black,420,1", ["ice"]),
    ("Chai latte,0,3", ["soy", "honey", "cinnamon"]),
    ("Flat white,510,4", ["decaf", "skim"]),
]:
    label = f"with line = {line!r} and extras = {extras!r}"
    m = checkkit.load_with(path, {"line": line, "extras": extras}, label)
    parts = line.split(",")
    fails = checkkit.expect_values(m, {
        "name": parts[0],
        "cost": int(parts[1]) * int(parts[2]),
        "summary": parts[0] + " with " + " and ".join(extras),
    })
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
checkkit.report(fails)
