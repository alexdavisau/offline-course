import json
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

FILES = [
    [{"place": "Bakery", "cents": 1250}, {"place": "Grocer", "cents": 4380}, {"place": "Bakery", "cents": 960}],
    [{"place": "Chemist", "cents": 2215}],
    [],
    [{"place": "Cafe", "cents": 450}, {"place": "Fuel", "cents": 7120}, {"place": "Cafe", "cents": 520},
     {"place": "Butcher", "cents": 3999}, {"place": "Cafe", "cents": 0}],
]

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
with tempfile.TemporaryDirectory() as tmp:
    for i, bills in enumerate(FILES):
        name = os.path.join(tmp, f"bills{i}.json")
        with open(name, "w", encoding="utf-8") as f:
            json.dump(bills, f, indent=2)
        label = f"with a file of {len(bills)} bill{'' if len(bills) == 1 else 's'}"
        m = checkkit.load_with(path, {"filename": name}, label)
        count, total = len(bills), sum(b["cents"] for b in bills)
        fails = checkkit.expect_values(m, {"count": count, "total": total})
        if not fails:
            summary = getattr(m, "summary", None)
            if not isinstance(summary, str):
                fails = [f"summary should be JSON text (str) from json.dumps, but it's {summary!r}"]
            else:
                try:
                    back = json.loads(summary)
                except ValueError:
                    back = None
                    fails = [f"summary is {summary!r}, which isn't JSON: make it with json.dumps"]
                if not fails and back != {"count": count, "total": total}:
                    fails = [f"summary is {summary!r}, which isn't an object of just count and total"]
        if fails:
            fails = [f"{label}, {fails[0]}"]
            break
checkkit.report(fails)
