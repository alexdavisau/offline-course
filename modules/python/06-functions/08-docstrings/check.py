import ast
import io
import os
import sys
import tokenize

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
NAME = "cents_to_text"
WHERE = "put a string in quotes as the first line inside the def"


def misplaced():
    """Why there's no docstring, when the learner tried: a # comment at the top of the
    body or just above the def ("comment"), a string above the def ("above"), or None."""
    with open(path, encoding="utf-8") as f:
        source = f.read()
    tree = ast.parse(source)
    defs = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == NAME]
    node = defs[-1]
    previous = None
    for top in tree.body:
        if top is node:
            break
        previous = top
    if (
        isinstance(previous, ast.Expr)
        and isinstance(previous.value, ast.Constant)
        and isinstance(previous.value.value, str)
    ):
        return "above"
    first = node.body[0].lineno
    for tok in tokenize.generate_tokens(io.StringIO(source).readline):
        if tok.type == tokenize.COMMENT and node.lineno - 1 <= tok.start[0] < first:
            return "comment"
    return None


fails = []
params = checkkit.function_params(path, NAME)
if params is None:
    fails = [f"main.py should still define {NAME} with def — press Reset to get it back"]
else:
    doc = checkkit.docstring_of(path, NAME)
    if doc is None or not doc.strip():
        why = misplaced() if doc is None else None
        if why == "comment":
            fails = [f"a comment isn't a docstring: {WHERE}"]
        elif why == "above":
            fails = [f"that string is above the def, so it isn't a docstring: {WHERE}"]
        elif doc is not None:
            fails = [f"the docstring is empty: write what {NAME} does inside the quotes"]
        else:
            fails = [f"give {NAME} a docstring: {WHERE}"]
    else:
        m = checkkit.load_module(path)
        for cents in [5445, 7, 100]:
            value, _ = checkkit.call(m, NAME, (cents,))
            if value != f"${cents // 100} and {cents % 100} cents":
                fails = [f"{NAME}({cents}) gives back something different now: add only the docstring, and keep the code as it was"]
                break
checkkit.report(fails)
