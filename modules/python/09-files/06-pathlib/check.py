import os
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
with tempfile.TemporaryDirectory() as tmp:
    there = os.path.join(tmp, "data", "bills.csv")
    os.makedirs(os.path.dirname(there))
    with open(there, "w", encoding="utf-8") as f:
        f.write("a,b\n")
    for name in [there, os.path.join(tmp, "missing.json"), os.path.join(tmp, "data", "march.backup.txt"), "orders.csv"]:
        p = pathlib.Path(name)
        label = f"with filename = {name!r}"
        m = checkkit.load_with(path, {"filename": name}, label)
        fails = checkkit.expect_values(m, {"found": p.exists(), "report_name": p.stem + "-report.txt", "kind": p.suffix})
        if fails:
            fails = [f"{label}, {fails[0]}"]
            break
checkkit.report(fails)
