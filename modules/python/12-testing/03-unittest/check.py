import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

GOOD = "def tip(cents, percent):\n    return cents * percent // 100\n"
BUGS = [
    ("one that rounds to the nearest cent", "def tip(cents, percent):\n    return round(cents * percent / 100)\n"),
    ("one that gives back a decimal", "def tip(cents, percent):\n    return cents * percent / 100\n"),
    ("one that's out by a factor of 10", "def tip(cents, percent):\n    return cents * percent // 10\n"),
]


def test_methods():
    """The number of test_ functions in the file's TestCase classes."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    count = 0
    for node in ast.walk(tree):
        if isinstance(node, ast.ClassDef) and any(
            (isinstance(b, ast.Attribute) and b.attr == "TestCase") or (isinstance(b, ast.Name) and b.id == "TestCase")
            for b in node.bases
        ):
            count += sum(1 for f in node.body if isinstance(f, ast.FunctionDef) and f.name.startswith("test"))
    return count


def runs_main():
    """True if unittest.main() (or main() from `from unittest import main`) is called under the main guard."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    for node in tree.body:
        if isinstance(node, ast.If) and "__main__" in ast.unparse(node.test) and "__name__" in ast.unparse(node.test):
            for sub in ast.walk(node):
                if isinstance(sub, ast.Call) and (
                    (isinstance(sub.func, ast.Attribute) and sub.func.attr == "main")
                    or (isinstance(sub.func, ast.Name) and sub.func.id == "main")
                ):
                    return True
    return False


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
if test_methods() < 3:
    fails = ["write a class Name(unittest.TestCase): with at least three test_ functions in it"]
elif not runs_main():
    fails = ["run the tests with unittest.main(), under if __name__ == \"__main__\":"]
else:
    with tempfile.TemporaryDirectory() as tmp:
        code, out, err = runkit.run_result(runkit.swap_function(path, "tip", GOOD, tmp))
        if code != 0 or "Ran 0 tests" in err:
            fails = ["your tests don't all pass on the right tip: press Run to see which, and check each expected answer by hand"]
        else:
            for what, source in BUGS:
                code, out, err = runkit.run_result(runkit.swap_function(path, "tip", source, tmp))
                if code == 0:
                    fails = [f"your tests all pass on a broken tip, {what}: add a test that would catch it"]
                    break
checkkit.report(fails)
