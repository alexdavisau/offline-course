# Checks one goal of the csv-to-sql project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Spaces at the end of a line, and blank lines at the end of the file, are ignored.
import os
import re
import sqlite3
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

NAME = "menu.csv"
path = os.path.join(os.environ["WORK_DIR"], NAME)
goal = sys.argv[1] if len(sys.argv) > 1 else ""

# The starter's rows: id, name, category, price (as written).
ROWS = [
    ("20", "Hot chocolate", "coffee", "5.50"),
    ("21", "Iced tea", "cold drinks", "5.50"),
    ("22", "Spiced chai", "tea", "5.00"),
    ("23", "Green tea", "tea", "4.50"),
    ("24", "Lemon tart", "food", "6.50"),
    ("25", "Cheese scone", "food", "4.50"),
    ("26", "Fruit toast", "food", "5.00"),
    ("27", "Turkish eggs", "food", "17.50"),
    ("28", "Granola bowl", "food", "13.00"),
    ("29", "Short black", "coffee", "4.00"),
    ("30", "Magic", "coffee", "5.00"),
    ("31", "Flat white decaf", "coffee", "5.50"),
    ("32", "Soy latte", "coffee", "5.50"),
    ("33", "Banana smoothie", "cold drinks", "8.00"),
    ("34", "Ginger beer", "cold drinks", "5.00"),
    ("35", "Earl grey", "tea", "4.50"),
    ("36", "Brownie", "food", "5.50"),
    ("37", "Toastie", "food", "9.50"),
    ("38", "Porridge", "food", "11.00"),
    ("39", "Affogato", "coffee", "7.00"),
]
SHAPE = re.compile(r"^INSERT INTO items VALUES \((.*)\);$")
FIELDS = re.compile(r"^(\d+), '([^']*)', '([^']*)', (\d+\.\d+)$")

try:
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
except FileNotFoundError:
    checkkit.report([f"{NAME} doesn't exist yet"])
    sys.exit(0)

lines = [line.rstrip() for line in text.split("\n")]
while lines and lines[-1] == "":
    lines.pop()

failures = []
if goal == "inserts":
    if len(lines) != len(ROWS):
        failures.append(f"the file should still have {len(ROWS)} lines, one per menu item, but it has {len(lines)}")
    else:
        bad = [n for n, line in enumerate(lines, 1) if not SHAPE.match(line)]
        if bad:
            failures.append(
                f"line {bad[0]} doesn't start with 'INSERT INTO items VALUES (' and end with ');' "
                f"({len(bad)} line(s) like that)"
            )
elif goal == "values":
    for n, line in enumerate(lines, 1):
        shape = SHAPE.match(line)
        fields = FIELDS.match(shape.group(1)) if shape else None
        if not fields:
            failures.append(
                f"line {n}'s values aren't in the form 20, 'name', 'category', 5.50: "
                "a comma and a space between them, the two words in single quotes, the numbers without"
            )
            break
        if n <= len(ROWS) and fields.groups() != ROWS[n - 1]:
            failures.append(f"line {n}'s values differ from that line of the starter: the id, name, category and price stay as they were")
            break
elif goal == "runs":
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE items (item_id INTEGER PRIMARY KEY, name TEXT, category TEXT, price REAL)")
    try:
        db.executescript("\n".join(lines))
        count = db.execute("SELECT COUNT(*) FROM items").fetchone()[0]
    except sqlite3.Error as e:
        failures.append(f"SQLite can't run the file: {str(e).splitlines()[0]}")
    else:
        if count != len(ROWS):
            failures.append(f"SQLite ran the file but added {count} item(s): there should be one per line")
else:
    failures.append(f"unknown goal '{goal}'")
checkkit.report(failures)
