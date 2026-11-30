import ast
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def catches_value_error():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    for n in ast.walk(tree):
        if isinstance(n, ast.Try):
            for h in n.handlers:
                names = h.type.elts if isinstance(h.type, ast.Tuple) else [h.type]
                if any(isinstance(t, ast.Name) and t.id == "ValueError" for t in names):
                    return True
    return False


fails = []
params = checkkit.function_params(path, "to_cents")
if params is None:
    fails = ["define to_cents with def, above the prints"]
elif len(params) != 1:
    fails = ["to_cents should take one parameter: the text"]
elif not catches_value_error():
    fails = ["put the int(...) call in a try block, with except ValueError: after it"]
else:
    m = checkkit.load_module(path)
    for text, want in [("550", 550), (" 42 ", 42), ("0", 0), ("-15", -15), ("abc", None), ("", None), ("5.50", None)]:
        value, _ = checkkit.call(m, "to_cents", (text,))
        if want is None and value is not None:
            fails = [f"to_cents({text!r}) gave back {value!r}: text that isn't a whole number should give back None"]
        elif want is not None:
            msg = checkkit.expect_equal(value, want, f"to_cents({text!r})")
            if msg:
                fails = [msg]
        if fails:
            break
checkkit.report(fails)
