"""Checks one goal of the splitbill-cli project, named by the first argument.

Each goal runs main.py with arguments, on CSV files the check writes to a temporary folder.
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

STARTER = [("Pizza", 1850, 2), ("Tap water", 0, 4), ("Garlic bread", 650, 1), ("Lemonade", 425, 4), ("Ham, cheese and pineapple", 1600, 1)]
FIFTY = [("Soup, pumpkin", 1500, 2), ("Bread, sourdough", 1000, 2)]
FREE = [("Tap water", 0, 3), ("Bread roll", 0, 2)]
BIG = [("Wings", 1000, 3), ("Cola", 250, 10), ("Cake", 750, 2), ("Chips", 500, 5), ("Dip", 300, 1)]


def csv_text(rows):
    def cell(v):
        v = str(v)
        return f'"{v}"' if "," in v else v
    return "name,price,quantity\n" + "".join(",".join(cell(v) for v in r) + "\n" for r in rows)


def tag(q):
    return " (bulk)" if q >= 10 else " (many)" if q >= 5 else ""


def money(c):
    return f"${c // 100} and {c % 100} cents"


def bill(rows, people=1, tip_percent=0):
    lines, total = [], 0
    for name, price, qty in rows:
        if price == 0:
            continue
        total += price * qty
        lines.append(f"{qty} x {name}: {price * qty} cents{tag(qty)}")
    discount = total // 10 if total >= 5000 else 0
    after = total - discount
    tip = after * tip_percent // 100
    to_pay = after + tip
    lines += [f"Total: {money(total)}", f"Discount: {discount} cents" if discount else "Discount: none",
              f"Tip: {tip} cents" if tip else "Tip: none", f"To pay: {money(to_pay)}",
              f"Each of {people} pays {to_pay // people} cents"]
    return lines


def shown(args):
    return "with no arguments" if not args else "with the arguments " + " ".join(args)


def traceback_message(how, err):
    return f"{how}, main.py stopped with a traceback ({err.strip().splitlines()[-1]}): catch the error and exit with a message instead"


fails = []
_tmp = tempfile.TemporaryDirectory()  # removed when the check ends
tmp = _tmp.name


def guarded_main_call():
    """True if the file has `if __name__ == "__main__":` at the top level, calling main()."""
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    for n in tree.body:
        if isinstance(n, ast.If) and isinstance(n.test, ast.Compare):
            parts = [n.test.left] + n.test.comparators
            names = {p.id for p in parts if isinstance(p, ast.Name)}
            texts = {p.value for p in parts if isinstance(p, ast.Constant)}
            if names == {"__name__"} and texts == {"__main__"} and isinstance(n.test.ops[0], ast.Eq):
                return any(isinstance(c, ast.Call) and isinstance(c.func, ast.Name) and c.func.id == "main"
                           for c in ast.walk(n))
    return False


def write(name, text):
    p = os.path.join(tmp, name)
    with open(p, "w", encoding="utf-8", newline="") as f:
        f.write(text)
    return p


if goal == "import":
    checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
    params = checkkit.function_params(path, "main")
    if params is None:
        fails = ["put the program in a function: def main():"]
    elif not guarded_main_call():
        fails = ['call main() only under if __name__ == "__main__": at the end of the file']
    else:
        # The check's own command line has arguments main.py doesn't expect, so a parse_args
        # that runs on import fails here as an exit().
        printed = checkkit.run_with(path, {}, "when main.py is imported")
        if printed.strip():
            fails = [f"when main.py is imported, it printed {printed.strip().splitlines()[0]!r}: call main() only under if __name__ == \"__main__\":"]
elif goal in ("bill", "options"):
    cases = [(STARTER, [], 1, 0), (FIFTY, [], 1, 0), (FREE, [], 1, 0)] if goal == "bill" else [
        (STARTER, ["--people", "4", "--tip", "10"], 4, 10), (BIG, ["--tip", "15", "--people", "3"], 3, 15), (FIFTY, ["--people", "2"], 2, 0)]
    for i, (rows, opts, people, tip) in enumerate(cases):
        src = write(f"orders{i}.csv", csv_text(rows))
        args = [src] + opts
        how = shown(["ORDERS"] + opts) + f" (a file of {len(rows)} orders)"
        code, out, err = runkit.run_result(path, args)
        if "Traceback" in err:
            fails = [traceback_message(how, err)]
        elif code != 0:
            fails = [f"{how}, main.py exited with code {code}: " + (err.strip().splitlines()[-1] if err.strip() else "it should exit normally")]
        else:
            msg = checkkit.expect_output(out, bill(rows, people, tip), how)
            if msg:
                fails = [msg]
        if fails:
            break
elif goal == "missing":
    nowhere = os.path.join(tmp, "no-such-orders.csv")
    code, out, err = runkit.run_result(path, [nowhere])
    how = "with a file that isn't there"
    if "Traceback" in err:
        fails = [traceback_message(how, err)]
    elif code != 1:
        fails = [f"{how}, main.py exited with code {code}: exit with 1, as sys.exit(\"message\") does"]
    elif "no-such-orders.csv" not in err:
        fails = [f"{how}, the message on standard error doesn't name the file: say which file couldn't be found"]
    elif out.strip():
        fails = [f"{how}, main.py printed {out.strip().splitlines()[0]!r}: with no file, print nothing, only the message"]
elif goal == "bad-number":
    bad_price = "name,price,quantity\nPizza,1850,2\nGarlic bread,abc,1\nLemonade,425,4\n"
    bad_qty = "name,price,quantity\nPizza,1850,2\nCola,250,10\nCake,750,2.5\n"
    for name, text, line in [("bad-price.csv", bad_price, 3), ("bad-quantity.csv", bad_qty, 4)]:
        how = f"with a file whose line {line} has a {'price' if line == 3 else 'quantity'} that isn't a whole number"
        code, out, err = runkit.run_result(path, [write(name, text)])
        if "Traceback" in err:
            fails = [traceback_message(how, err)]
        elif code != 1:
            fails = [f"{how}, main.py exited with code {code}: exit with 1 and a message"]
        elif f"line {line}" not in err:
            fails = [f"{how}, the message on standard error doesn't say \"line {line}\": name the line, counting the header as line 1"]
        if fails:
            break
elif goal == "bad-options":
    src = write("orders.csv", csv_text(STARTER))
    for opts in [["--people", "0"], ["--people", "four"], ["--tip", "lots"]]:
        how = shown(["ORDERS"] + opts)
        code, out, err = runkit.run_result(path, [src] + opts)
        if "Traceback" in err:
            fails = [traceback_message(how, err)]
        elif code != 2:
            fails = [f"{how}, main.py exited with code {code}: refuse it through argparse (type=int, and parser.error for under 1), which exits with 2"]
        if fails:
            break
else:
    fails = [f"unknown goal {goal!r}"]
checkkit.report(fails)
