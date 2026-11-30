# Greet everyone named on the command line, or print the usage line.
import sys

names = sys.argv[1:]
if len(names) == 0:
    print("Usage: main.py NAME...")
for name in names:
    print(f"Hello, {name}!")
