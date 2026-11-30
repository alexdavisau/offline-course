import pathlib

filename = "orders.csv"

# Make a Path from filename, then found, report_name and kind.
p = pathlib.Path(filename)
found = p.exists()
report_name = p.stem + "-report.txt"
kind = p.suffix

print(found, report_name, kind)
