"""Checks one goal of the data-profiler project, named by the first argument.

Each goal runs main.py with data_file pointing at the check's own CSV files and profile_file at a
new file.
"""

import csv
import io
import json
import os
import sys
import tempfile
from collections import Counter

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

FILES = [
    ("the starting file", "id,name,suburb,postcode,visits\n101,Ana Silva,Fairfield,2165,12\n102,Ben Ito,,2000,n/a\n"
     "103,Cal Moore,Fairfield,2165,\n104,Dee Park,Glebe,2037,27\n105,,Glebe,,0\n104,Eli Ward,Newtown,2042,8\n"),
    ("a file with different columns", "sku,colour,price,stock\nT-1,red,1999, 4\nT-2,  ,1999,-2\nT-3,blue,,12\nT-4,red,24.50,0\n"
     "T-5,Red,1500, 4 \n"),
    ("a file with only a header", "when,what,amount\n"),
]


def profile(text):
    reader = csv.DictReader(io.StringIO(text))
    records = list(reader)
    lines, columns = [], {}
    for column in reader.fieldnames:
        values = [r[column] for r in records if r[column].strip() != ""]
        numbers, others = [], 0
        for v in values:
            try:
                numbers.append(int(v))
            except ValueError:
                others += 1
        columns[column] = {
            "blank": len(records) - len(values),
            "different": len(set(values)),
            "repeated": sorted(v for v, n in Counter(values).items() if n > 1),
            "not_whole": others,
            "range": [min(numbers), max(numbers)] if numbers else None,
        }
        line = f"{column}: {columns[column]['blank']} blank, {columns[column]['different']} different"
        ranged = bool(numbers) and others == 0
        lines.append((column, line, f", {min(numbers)} to {max(numbers)}" if ranged else ""))
    return lines, f"Records: {len(records)}", {"records": len(records), "columns": columns}


def q(text):
    return f'"{text}"'


fails = []
with tempfile.TemporaryDirectory() as tmp:
    for i, (what, text) in enumerate(FILES):
        src = os.path.join(tmp, f"data{i}.csv")
        out = os.path.join(tmp, f"profile{i}.json")
        with open(src, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        head = f"with {what}"
        printed = checkkit.run_with(path, {"data_file": src, "profile_file": out}, head)
        got = [x.rstrip() for x in printed.rstrip().splitlines()]
        lines, count_line, data = profile(text)
        if goal in ("lines", "ranges"):
            for n, (column, start, extra) in enumerate(lines):
                have = got[n] if n < len(got) else None
                starts = have is not None and have.startswith(start) and have[len(start):len(start) + 1] in ("", ",")
                if not starts:
                    fails = [f"{head}, line {n + 1} is " + (q(have) if have is not None else "missing")
                             + f", which isn't right for the column {column}"
                             + (" — its name, then its blanks and different values" if goal == "lines" else ": get the lines right first")]
                elif goal == "ranges" and have[len(start):] != extra:
                    fails = [f"{head}, the line for {column} is {q(have)}: "
                             + ("it should end with its range, smallest to largest" if extra
                                else "it shouldn't have a range, as not all its values are whole numbers")]
                if fails:
                    break
        elif goal == "count":
            have = got[-1] if got else None
            if have != count_line:
                fails = [f"{head}, the last line is " + (q(have) if have is not None else "missing") + ", which isn't the record count"]
        elif goal == "json":
            if not os.path.exists(out):
                fails = [f"{head}, no profile file was written: open profile_file with \"w\" and json.dump to it"]
            else:
                with open(out, encoding="utf-8") as f:
                    raw = f.read()
                try:
                    back = json.loads(raw)
                except ValueError:
                    fails = [f"{head}, the profile file isn't JSON: write it with json.dump"]
                else:
                    if back != data:
                        if not isinstance(back, dict) or set(back) != {"records", "columns"}:
                            fails = [f"{head}, the profile should be an object of just records and columns"]
                        elif back["records"] != data["records"]:
                            fails = [f"{head}, the profile's records is {back['records']!r}, which isn't right"]
                        elif not isinstance(back["columns"], dict) or list(back["columns"]) != list(data["columns"]):
                            fails = [f"{head}, the profile's columns should have one entry per column, in the file's order"]
                        else:
                            col = next(c for c in data["columns"] if back["columns"][c] != data["columns"][c])
                            entry = back["columns"][col]
                            if not isinstance(entry, dict) or set(entry) != set(data["columns"][col]):
                                fails = [f"{head}, the entry for {col} should be an object of just blank, different, repeated, not_whole and range"]
                            else:
                                key = next(k for k in ("blank", "different", "repeated", "not_whole", "range") if entry[k] != data["columns"][col][k])
                                fails = [f"{head}, the entry for {col} has {key} = {entry[key]!r}, which isn't right"]
                    elif "\n  " not in raw:
                        fails = [f"{head}, the profile is all on one line: lay it out with json.dump(..., indent=2)"]
        else:
            fails = [f"unknown goal {goal!r}"]
        if fails:
            break
checkkit.report(fails)
