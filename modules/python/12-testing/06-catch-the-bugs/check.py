"""Checks one goal of the catch-the-bugs project, named by the first argument.

The learner's tests run against the right split_bill and, for the bug goals, against a broken
one swapped in for it (runkit.swap_function). Exit code 0 from unittest.main() means all passed.
"""

import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

GOOD = '''
def split_bill(total, people, tip_percent=0):
    if people < 1:
        raise ValueError("people must be 1 or more")
    to_pay = total + total * tip_percent // 100
    share, extra = divmod(to_pay, people)
    return [share + 1 if i < extra else share for i in range(people)]
'''
BUGS = {
    "shares": ("one where a cent or two go missing", '''
def split_bill(total, people, tip_percent=0):
    if people < 1:
        raise ValueError("people must be 1 or more")
    to_pay = total + total * tip_percent // 100
    return [to_pay // people] * people
'''),
    "order": ("one where the last people, not the first, pay the extra cent", '''
def split_bill(total, people, tip_percent=0):
    if people < 1:
        raise ValueError("people must be 1 or more")
    to_pay = total + total * tip_percent // 100
    share, extra = divmod(to_pay, people)
    return [share + 1 if i >= people - extra else share for i in range(people)]
'''),
    "tip": ("one that forgets the tip", '''
def split_bill(total, people, tip_percent=0):
    if people < 1:
        raise ValueError("people must be 1 or more")
    share, extra = divmod(total, people)
    return [share + 1 if i < extra else share for i in range(people)]
'''),
    "refuse": ("one that gives back [] for 0 people instead of raising", '''
def split_bill(total, people, tip_percent=0):
    if people < 1:
        return []
    to_pay = total + total * tip_percent // 100
    share, extra = divmod(to_pay, people)
    return [share + 1 if i < extra else share for i in range(people)]
'''),
}


def test_methods(tree):
    count = 0
    for node in ast.walk(tree):
        if isinstance(node, ast.ClassDef) and any(
            (isinstance(b, ast.Attribute) and b.attr == "TestCase") or (isinstance(b, ast.Name) and b.id == "TestCase")
            for b in node.bases
        ):
            count += sum(1 for f in node.body if isinstance(f, ast.FunctionDef) and f.name.startswith("test"))
    return count


def runs_main(tree):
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
with open(path, encoding="utf-8") as f:
    tree = ast.parse(f.read())
if test_methods(tree) < 4:
    fails = ["write a class Name(unittest.TestCase): with at least four test_ functions in it"]
elif not runs_main(tree):
    fails = ["run the tests with unittest.main(), under if __name__ == \"__main__\":"]
else:
    with tempfile.TemporaryDirectory() as tmp:
        code, out, err = runkit.run_result(runkit.swap_function(path, "split_bill", GOOD, tmp))
        if code != 0:
            fails = ["your tests don't all pass on the right split_bill: press Run to see which, and check each expected answer against the rules"]
        elif goal in BUGS:
            # The shares goal has two broken versions to catch; each other goal has one.
            for key in (goal, "order") if goal == "shares" else (goal,):
                what, source = BUGS[key]
                code, out, err = runkit.run_result(runkit.swap_function(path, "split_bill", source, tmp))
                if code == 0:
                    fails = [f"your tests all pass on a broken split_bill, {what}: add a test that would catch it"]
                    break
        elif goal != "good":  # "order" is part of "shares", not a goal of its own
            fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
