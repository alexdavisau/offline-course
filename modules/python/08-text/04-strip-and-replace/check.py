import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for raw in ["  flat white  ", "  iced long black\n", "mocha", " chai latte ", "\tHOT CHOCOLATE "]:
    label = f"with raw = {raw!r}"
    m = checkkit.load_with(path, {"raw": raw}, label)
    fails = checkkit.expect_values(m, {"name": raw.strip().title(), "slug": raw.strip().lower().replace(" ", "-")})
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
checkkit.report(fails)
