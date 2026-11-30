import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
params = checkkit.function_params(path, "split")
if params is None:
    fails = ["define split with def, above the prints"]
elif len(params) != 2:
    fails = ["split should take two parameters: total, then people"]
elif not checkkit.has_node(path, ast.Raise):
    fails = ["split should raise a ValueError when people is less than 1: raise ValueError(\"...\")"]
else:
    m = checkkit.load_module(path)
    for args, want in [((1000, 4), 250), ((999, 1), 999), ((0, 3), 0), ((1000, 0), ValueError), ((1000, -2), ValueError)]:
        shown = f"split{args!r}"
        value, printed, error = runkit.call_raises(m, "split", args)
        if want is ValueError:
            if error is None:
                fails = [f"{shown} gave back {value!r}: with fewer than 1 person it should raise a ValueError"]
            elif type(error) is not ValueError:
                fails = [f"{shown} raised {type(error).__name__}, not ValueError — check people before dividing, and raise ValueError"]
            elif not str(error).strip():
                fails = [f"{shown} raised a ValueError with no message: put one in the brackets, saying what's allowed"]
        elif error is not None:
            fails = [f"{shown} raised {type(error).__name__}: {error} — only fewer than 1 person is an error"]
        else:
            msg = checkkit.expect_equal(value, want, shown)
            if msg:
                fails = [msg]
        if fails:
            break
checkkit.report(fails)
