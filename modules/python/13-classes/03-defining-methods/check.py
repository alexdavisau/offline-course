import contextlib
import io
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

TABS = [
    [],
    [("Scone", 480)],
    [("Tea", 450), ("Toastie", 1150), ("Big breakfast", 2490), ("Juice", 700), ("Muffin", 550)],
]


def run(m):
    Tab = getattr(m, "Tab", None)
    if not isinstance(Tab, type):
        return "define a class named Tab"
    for name in ("add", "total", "dearest"):
        if not callable(getattr(Tab, name, None)):
            return f"Tab has no method {name}: define it inside the class, indented, with self first"
    other = Tab("Other")
    other.add("Decoy", 99999)
    for lines in TABS:
        tab = Tab("Test")
        for item, cents in lines:
            tab.add(item, cents)
        what = "an empty tab" if not lines else f"a tab of {', '.join(f'{i} ({c})' for i, c in lines)}"
        if tab.lines != lines:
            return f"after adding to {what}, lines is {tab.lines!r}: add should append the tuple (item, cents)"
        total = tab.total()
        if total != sum(c for _, c in lines) or type(total) is not int:
            return f"for {what}, total() gave back {total!r}, which isn't right"
        dearest = tab.dearest()
        want = max(lines, key=lambda line: line[1])[0] if lines else None
        if dearest != want:
            return f"for {what}, dearest() gave back {dearest!r}, which isn't right"
    if other.lines != [("Decoy", 99999)]:
        return "adding to one tab changed another: keep the lines in self.lines, made in __init__"
    return None


m = checkkit.load_module(path)
try:
    with contextlib.redirect_stdout(io.StringIO()):  # anything the methods print stays out of the verdict
        problem = run(m)
except Exception as error:  # noqa: BLE001 - a learner's method raising is a fail with its message
    problem = f"a method raised {type(error).__name__}: {error}"
checkkit.report([problem] if problem else [])
