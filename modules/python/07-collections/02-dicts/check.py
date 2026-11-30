import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
for start in [{"apples": 4, "pears": 7}, {"pears": 0}, {"pears": 3, "figs": 1, "kiwis": 2}]:
    label = f"with stock = {start!r}"
    m = checkkit.load_with(path, {"stock": start}, label)
    want = dict(start)
    want["plums"] = 12
    want["pears"] = start["pears"] + 5
    got = getattr(m, "stock", None)
    if not isinstance(got, dict):
        fails = [f"{label}, stock should still be a dict, but it's {got!r}"]
    elif "plums" not in got:
        fails = [f"{label}, stock has no plums yet: add them with stock[\"plums\"] = ..."]
    elif got.get("plums") != 12:
        fails = [f"{label}, plums is {got['plums']!r}, which isn't the number the task asks for"]
    elif got.get("pears") != want["pears"]:
        fails = [f"{label}, pears ended up as {got.get('pears')!r}, which isn't 5 more than it started — add 5 to the value already there"]
    elif got != want:
        fails = [f"{label}, stock ended up as {got!r}, which isn't right — only plums and pears should change"]
    elif not hasattr(m, "has_figs"):
        fails = ["has_figs isn't defined in main.py"]
    else:
        msg = checkkit.expect_equal(m.has_figs, "figs" in start, f"{label}, has_figs")
        if msg:
            fails = [msg + " — ask whether \"figs\" is in stock with the in keyword"]
    if fails:
        break
checkkit.report(fails)
