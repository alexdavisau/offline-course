import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
params = checkkit.function_params(path, "share")
if params is None:
    fails = ["define share with def, above the two print lines"]
elif len(params) != 2:
    fails = ["share should take two parameters: to_pay, then friends"]
elif params[1][1] is checkkit.NO_DEFAULT:
    fails = [
        f"share(5445) doesn't fit share's parameters: it leaves out {params[1][0]}, "
        "so give it a default in the def line, with ="
    ]
else:
    m = checkkit.load_module(path)
    for args in [(5445,), (5445, 3), (4000,), (4000, 2)]:
        to_pay = args[0]
        friends = args[1] if len(args) > 1 else 4
        shown = f"share({', '.join(str(a) for a in args)})"
        value, _ = checkkit.call(m, "share", args)
        if value is None:
            fails = [f"{shown} gave back None: end share with return and the share"]
            break
        msg = checkkit.expect_equal(value, to_pay // (friends * 100), shown)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
