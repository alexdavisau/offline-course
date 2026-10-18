import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

fails = []
params = checkkit.function_params(path, "show_price")
if params is None:
    fails = ["define show_price with def, above the two calls"]
elif len(params) != 2:
    fails = ["show_price should take two parameters: name, then cents"]
else:
    m = checkkit.load_module(path)
    for name, cents in [("Tea", 450), ("Mocha", 550)]:
        shown = f'show_price("{name}", {cents})'
        _, printed = checkkit.call(m, "show_price", (name, cents), label=f'with "{name}" and {cents}')
        got = [line.rstrip() for line in printed.rstrip().splitlines()]
        if got == [f"{name}: {cents} cents"]:
            continue
        if not got:
            fails = [f"{shown} printed nothing: the body should print the line"]
        elif len(got) > 1:
            fails = [f"{shown} printed {len(got)} lines: it should print one"]
        else:
            fails = [
                f'{shown} printed "{got[0]}", which isn\'t right — use the parameters, '
                "name then cents, in the line, not words or numbers typed in"
            ]
        break
checkkit.report(fails)
