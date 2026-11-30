import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def uses_csv_reader():
    with open(path, encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return any(
        isinstance(n, ast.Attribute) and n.attr in ("reader", "DictReader")
        and isinstance(n.value, ast.Name) and n.value.id == "csv"
        for n in ast.walk(tree)
    ) or any(
        isinstance(n, ast.ImportFrom) and n.module == "csv" for n in ast.walk(tree)
    )


FILES = [
    ("name,item,cents\nMia,Latte,550\nSam,\"Ham, cheese and tomato toastie\",950\nAva,Chai,520\n", 3, 2020),
    ("name,item,cents\nEli,Muffin,480\n", 1, 480),
    ("name,item,cents\nGus,\"Soup, bread and butter\",1250\nFay,\"Tea, pot for two\",900\nIvy,Wrap,1100\nKai,Juice,0\n", 4, 3250),
    ("name,item,cents\nLeo,\"Soup of the day,\nwith bread\",1450\nPia,Roll,150\n", 2, 1600),
    ("name,item,cents\n", 0, 0),
]

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
if not uses_csv_reader():
    fails = ["import csv at the top, and read the file with csv.reader"]
else:
    with tempfile.TemporaryDirectory() as tmp:
        for i, (text, count, total) in enumerate(FILES):
            name = os.path.join(tmp, f"orders{i}.csv")
            with open(name, "w", encoding="utf-8", newline="") as f:
                f.write(text)
            label = f"with a file of {count} order{'' if count == 1 else 's'}"
            m = checkkit.load_with(path, {"filename": name}, label)
            fails = checkkit.expect_values(m, {"count": count, "total": total})
            if fails:
                fails = [f"{label}, {fails[0]}"]
                break
checkkit.report(fails)
