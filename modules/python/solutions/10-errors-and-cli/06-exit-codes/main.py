import sys

to_pay = 5445

# Read the number of people from the command line, then print each share.
args = sys.argv[1:]
if len(args) != 1:
    sys.exit("usage: main.py PEOPLE")
try:
    people = int(args[0])
except ValueError:
    sys.exit("people must be a whole number, 1 or more")
if people < 1:
    sys.exit("people must be a whole number, 1 or more")
print(f"Each of {people} pays {to_pay // people} cents")
