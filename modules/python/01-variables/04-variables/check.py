import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

m = checkkit.load_module(path)
fails = checkkit.expect_values(m, {"name": "Sam"})
if not fails:
    msg = checkkit.expect_equal(checkkit.run_script(path).strip(), "Sam", "printed output")
    if msg:
        fails.append(msg)
    elif not checkkit.prints_name(path, "name"):
        fails.append("the output is right, but print it with the variable: print(name)")
checkkit.report(fails)
