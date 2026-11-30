import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
params = checkkit.function_params(path, "row")
if params is None:
    fails = ["define row with def, above the three prints"]
elif len(params) != 2:
    fails = ["row should take two parameters: name, then cents"]
else:
    m = checkkit.load_module(path)
    for name, cents in [("Pizza", 1850), ("Tea", 5), ("Lamington", 1005), ("Water", 0), ("Feast", 99999), ("Scone", 450)]:
        shown = f"row({name!r}, {cents})"
        value, printed = checkkit.call(m, "row", (name, cents))
        want = f"{name:<12}{cents / 100:>8.2f}"
        if value is None:
            fails = [f"{shown} gave back None: " + ("return the line instead of printing it" if printed.strip() else "end row with return and the line")]
        elif not isinstance(value, str):
            fails = [f"{shown} should give back text (str), but it's {value!r} ({type(value).__name__})"]
        elif value != want:
            hint = "it should be 20 characters wide" if len(value) != 20 else "check the alignment and the two decimal places"
            fails = [f"{shown} gave back {value!r}, which isn't right — {hint}"]
        if fails:
            break
checkkit.report(fails)
