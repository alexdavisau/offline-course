import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def badge(name):
    words = name.split()
    if not words:
        return "Guest"
    if len(words) == 1:
        return words[0].title()
    return words[0].title() + " " + words[-1].title()


CASES = ["sam", "  priya  ", "lee chen", "mary jane watson", "", "   ", "mCDONALD", "ana maria de la cruz", "\tkim\tpark\t", "Jo"]

fails = []
with open(path, encoding="utf-8") as f:
    source = f.read()
TESTS = ["test_one_word", "test_spaces_dropped", "test_two_words", "test_middle_names_dropped", "test_empty", "test_only_spaces"]
if any(f"def {t}(self)" not in source for t in TESTS):
    fails = ["one of the lesson's tests is missing: press Reset to get them back, then write only badge"]
elif checkkit.function_params(path, "badge") is None:
    fails = ["define badge(name) with def, above the test class"]
else:
    m = checkkit.load_module(path)
    for name in CASES:
        value, printed, error = runkit.call_raises(m, "badge", (name,), label=f"badge({name!r})")
        if error is not None:
            fails = [f"badge({name!r}) raised {type(error).__name__}: {error}"]
        elif value != badge(name):
            fails = [f"badge({name!r}) gave back {value!r}, which isn't right"]
        if fails:
            break
    if not fails:
        code, out, err = runkit.run_result(path)
        if code != 0:
            fails = ["the lesson's tests don't all pass: press Run to see which (and keep the tests as they were)"]
checkkit.report(fails)
