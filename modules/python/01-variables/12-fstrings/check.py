import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
m = checkkit.load_module(path)
fails = checkkit.expect_values(m, {"summary": "Sam is 17 years old."})


def slots(fstring):
    """Variable names used in the f-string's {} slots."""
    return {
        n.id
        for v in fstring.values
        if isinstance(v, ast.FormattedValue)
        for n in ast.walk(v.value)
        if isinstance(n, ast.Name)
    }


if not fails:
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    used = set()
    for n in ast.walk(tree):
        if isinstance(n, (ast.Assign, ast.AnnAssign)) and isinstance(n.value, ast.JoinedStr):
            targets = n.targets if isinstance(n, ast.Assign) else [n.target]
            if any(isinstance(t, ast.Name) and t.id == "summary" for t in targets):
                used |= slots(n.value)
    missing = [name for name in ("name", "age") if name not in used]
    if missing:
        fails.append(
            "summary has the right text, but build it with an f-string that has a {} slot for "
            + " and ".join(missing)
        )
checkkit.report(fails)
