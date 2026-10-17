import ast

import os
import sys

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
        if not any(isinstance(n, ast.JoinedStr) for n in ast.walk(tree)):
            fails.append("summary has the right text, but it isn't built with an f-string")
checkkit.report(fails)
