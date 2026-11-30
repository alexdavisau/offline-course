import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for visitors in [["Ana", "Ben", "Ana", "Cal", "Ben", "Ana"], ["Dee", "Eli"], [], ["Fay", "Fay", "Fay", "Gus"]]:
    label = f"with visitors = {visitors!r}"
    m = checkkit.load_with(path, {"visitors": visitors}, label)
    fails = checkkit.expect_values(m, {"unique": set(visitors), "count": len(set(visitors))})
    if fails:
        fails = [f"{label}, {fails[0]}"]
        break
checkkit.report(fails)
