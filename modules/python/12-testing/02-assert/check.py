import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

GOOD = '''
def initials(name):
    letters = ""
    for word in name.split():
        letters = letters + word[0].upper()
    return letters
'''
BUGS = [
    ("one that gives back only the first initial", '''
def initials(name):
    return name[0].upper()
'''),
    ("one that doesn't capitalise", '''
def initials(name):
    letters = ""
    for word in name.split():
        letters = letters + word[0]
    return letters
'''),
    ("one that stops after two words", '''
def initials(name):
    words = name.split()
    letters = ""
    for word in words[:2]:
        letters = letters + word[0].upper()
    return letters
'''),
]


def asserts():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return sum(1 for n in ast.walk(tree) if isinstance(n, ast.Assert))


fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
if asserts() < 3:
    fails = ["write at least three assert lines below initials: assert initials(...) == \"...\""]
else:
    with tempfile.TemporaryDirectory() as tmp:
        code, out, err = runkit.run_result(runkit.swap_function(path, "initials", GOOD, tmp))
        if code != 0:
            last = err.strip().splitlines()[-1] if err.strip() else f"exit code {code}"
            fails = [f"your tests fail on the right initials ({last}): check each expected answer by hand"]
        elif "All tests passed" not in out:
            fails = ["your tests pass, but print \"All tests passed\" at the end, so Run shows it"]
        else:
            for what, source in BUGS:
                code, out, err = runkit.run_result(runkit.swap_function(path, "initials", source, tmp))
                if code == 0:
                    fails = [f"your tests all pass on a broken initials, {what}: add an assert that would catch it"]
                    break
checkkit.report(fails)
