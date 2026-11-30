import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

def guarded_main_call():
    """True if the file has `if __name__ == "__main__":` at the top level, calling main()."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    for n in tree.body:
        if isinstance(n, ast.If) and isinstance(n.test, ast.Compare):
            parts = [n.test.left] + n.test.comparators
            names = {p.id for p in parts if isinstance(p, ast.Name)}
            texts = {p.value for p in parts if isinstance(p, ast.Constant)}
            if names == {"__name__"} and texts == {"__main__"} and isinstance(n.test.ops[0], ast.Eq):
                return any(isinstance(c, ast.Call) and isinstance(c.func, ast.Name) and c.func.id == "main"
                           for c in ast.walk(n))
    return False


WANT = ["Each of 3 pays 1815 cents", "Each of 4 pays 1361 cents"]

fails = []
params = checkkit.function_params(path, "main")
if params is None:
    fails = ["move the two prints into a function: def main():"]
elif params:
    fails = ["main should take no parameters: def main():"]
elif not guarded_main_call():
    fails = ['call main() under if __name__ == "__main__": at the end of the file, at the left edge']
else:
    printed = checkkit.run_with(path, {}, "when main.py is imported")
    if printed.strip():
        fails = [f"when main.py is imported, it printed {printed.strip().splitlines()[0]!r}: nothing should run on import"]
    else:
        m = checkkit.load_module(path)
        for args in [(5445, 3), (1000, 4), (7, 2)]:
            value, _ = checkkit.call(m, "share", args)
            msg = checkkit.expect_equal(value, args[0] // args[1], f"share{args!r}")
            if msg:
                fails = [msg + " — keep share as it was"]
                break
        if not fails:
            msg = checkkit.expect_output(runkit.run_script(path), WANT, "when main.py is run")
            if msg:
                fails = [msg]
checkkit.report(fails)
