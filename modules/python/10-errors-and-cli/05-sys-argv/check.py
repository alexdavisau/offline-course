import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
for args in [[], ["Ana"], ["Ana", "Ben", "Cal"], ["Mary", "Jane"], ["Mary Jane"]]:
    shown = "with no arguments" if not args else "with the arguments " + " ".join(f'"{a}"' if " " in a else a for a in args)
    out = runkit.run_script(path, args)
    want = [f"Hello, {a}!" for a in args] if args else ["Usage: main.py NAME..."]
    msg = checkkit.expect_output(out, want, shown)
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
