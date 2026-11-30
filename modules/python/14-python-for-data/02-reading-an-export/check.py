import csv
import io
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

MEMBERS = 'id,name,suburb,postcode,visits\n101,Ana Silva,Fairfield,2165,12\n102,Ben Ito,,2000,n/a\n103,Cal Moore,Fairfield,2165,\n104,Dee Park,Glebe,2037,27\n105,,Glebe,,0\n104,Eli Ward,Newtown,2042,8\n'

FILES = [
    ("the members export", MEMBERS),
    ("an export with different columns", "name,email,joined\nKai Brown,kai@example.com,2026-01-04\n,pat@example.com,\nIvy Lee,,2025-11-30\n"),
    ("an export with only a header", "id,name,suburb\n"),
    ("an export with a comma in a name", 'id,name\n7,"Nguyen, Thi"\n8,Raj Patel\n'),
]

fails = []
checkkit.has_node(path, "For")  # stops on a syntax error with the usual line
with tempfile.TemporaryDirectory() as tmp:
    for i, (what, text) in enumerate(FILES):
        name = os.path.join(tmp, f"export{i}.csv")
        with open(name, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        reader = csv.DictReader(io.StringIO(text))
        records = list(reader)
        label = f"with {what}"
        m = checkkit.load_with(path, {"filename": name}, label)
        fails = checkkit.expect_values(m, {"columns": list(reader.fieldnames), "count": len(records)})
        if not fails:
            got = getattr(m, "records", None)
            if not isinstance(got, list) or [dict(r) for r in got if isinstance(r, dict)] != records or len(got) != len(records):
                fails = ["records should be the list of records, one dict each, as csv.DictReader reads them"]
        if not fails:
            fails = checkkit.expect_values(m, {"names": [r["name"] for r in records]})
        if fails:
            fails = [f"{label}, {fails[0]}"]
            break
checkkit.report(fails)
