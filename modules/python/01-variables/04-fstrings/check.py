import ast

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

work = os.environ["WORK_DIR"]

path = os.path.join(work, "main.py")
m = checkkit.load_module(path)
fails = []
if not hasattr(m, "summary"):
    fails.append("summary isn't defined in main.py")
else:
    msg = checkkit.expect_equal(m.summary, "Sam is 17 years old.", "summary")
    if msg:
        fails.append(msg)
    else:
        with open(path, encoding="utf-8") as f:
            tree = ast.parse(f.read())
        ok = any(
            isinstance(n, (ast.Assign, ast.AnnAssign))
            and any(
                isinstance(t, ast.Name) and t.id == "summary"
                for t in (n.targets if isinstance(n, ast.Assign) else [n.target])
            )
            and isinstance(n.value, ast.JoinedStr)
            and any(isinstance(v, ast.FormattedValue) for v in n.value.values)
            for n in ast.walk(tree)
        )
        if not ok:
            fails.append("summary has the right text, but it isn't built by an f-string that uses the variables")
checkkit.report(fails)
