import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def opens_with_encoding():
    """True if every open(...) call names an encoding."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    calls = [n for n in ast.walk(tree) if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "open"]
    return bool(calls) and all(any(k.arg == "encoding" for k in c.keywords) or len(c.args) >= 4 for c in calls)


FILES = [
    "Buy milk\nCall the plumber\nReturn library books\nBook the car service\n",
    "Only one thing today\n",
    "Pay the café\nWater the ferns\n",
    "Mon: gym\nTue: piano\nWed: rest\nThu: gym\nFri: market\nSat: beach\n",
]

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
with tempfile.TemporaryDirectory() as tmp:
    for i, text in enumerate(FILES):
        name = os.path.join(tmp, f"notes{i}.txt")
        with open(name, "w", encoding="utf-8") as f:
            f.write(text)
        lines = text.splitlines()
        label = f"with a file of {len(lines)} line{'s' if len(lines) > 1 else ''} starting {lines[0]!r}"
        m = checkkit.load_with(path, {"filename": name}, label)
        fails = checkkit.expect_values(m, {"count": len(lines), "first": lines[0]})
        if fails:
            msg = fails[0]
            if msg.startswith("first is") and "\\n" in msg:
                msg += " — the line still has its newline on the end: splitlines() removes it"
            fails = [f"{label}, {msg}"]
            break
if not fails and not opens_with_encoding():
    fails = ['the values are right, but give open the encoding too: open(filename, encoding="utf-8")']
checkkit.report(fails)
