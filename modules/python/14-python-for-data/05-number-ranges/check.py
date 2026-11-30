import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import runkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

MEMBERS = 'id,name,suburb,postcode,visits\n101,Ana Silva,Fairfield,2165,12\n102,Ben Ito,,2000,n/a\n103,Cal Moore,Fairfield,2165,\n104,Dee Park,Glebe,2037,27\n105,,Glebe,,0\n104,Eli Ward,Newtown,2042,8\n'


def rec(**fields):
    return dict(fields)


# The check's own records, with the shapes real exports have.
RECORDS = [
    rec(id="1", city="Perth", score="40", code="Z9"),
    rec(id="2", city="  ", score=" 7 ", code="A1"),
    rec(id="3", city="Hobart", score="", code="b2"),
    rec(id="3", city="Perth", score="n/a", code=""),
    rec(id="5", city="", score="1200", code="A1"),
    rec(id="6", city="Darwin", score="-3", code="Z9"),
    rec(id="7", city="hobart", score="7.5", code="b2"),
]


def load():
    """Load main.py with filename pointing at a copy of the members export."""
    tmp = tempfile.mkdtemp()
    name = os.path.join(tmp, "members.csv")
    with open(name, "w", encoding="utf-8", newline="") as f:
        f.write(MEMBERS)
    return checkkit.load_with(path, {"filename": name}, "with the members export")


def try_call(m, fn, args, label):
    if checkkit.function_params(path, fn) is None:
        checkkit._stop(f"define {fn} with def, above the code that uses it")
    value, printed, error = runkit.call_raises(m, fn, args, label=label)
    if error is not None:
        return None, f"{label} raised {type(error).__name__}: {error}"
    return value, None


def rows_text(rows):
    return f"{len(rows)} records" if len(rows) != 1 else "1 record"


def sort_out(rows, column):
    numbers, others = [], 0
    for r in rows:
        v = r[column]
        if v.strip() == "":
            continue
        try:
            numbers.append(int(v))
        except ValueError:
            others += 1
    return numbers, others


fails = []
m = load()
for rows in (RECORDS, RECORDS[:2], RECORDS[3:], []):
    for column in ("id", "score", "city"):
        what = f"with the check's {rows_text(rows)}"
        numbers, others = sort_out(rows, column)
        want = (min(numbers), max(numbers)) if numbers else None
        value, problem = try_call(m, "whole_range", (rows, column), f"whole_range(records, {column!r}), {what}")
        if problem is None and (value != want or (want is not None and (type(value) is not tuple or any(type(x) is not int for x in value)))):
            problem = f"whole_range(records, {column!r}), {what}, gave back {value!r}, which isn't right — compare the values as ints, not text"
        if problem is None:
            value, problem = try_call(m, "not_whole", (rows, column), f"not_whole(records, {column!r}), {what}")
            if problem is None and (value != others or type(value) is not int):
                problem = f"not_whole(records, {column!r}), {what}, gave back {value!r}, which isn't right — blanks don't count"
        if problem:
            fails = [problem]
            break
    if fails:
        break
checkkit.report(fails)
