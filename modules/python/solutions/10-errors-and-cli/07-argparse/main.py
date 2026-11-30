import argparse

to_pay = 5445

# Read people and --tip with argparse, then print each share.
parser = argparse.ArgumentParser(description="Split the bill.")
parser.add_argument("people", type=int)
parser.add_argument("--tip", type=int, default=0)
args = parser.parse_args()
total = to_pay + to_pay * args.tip // 100
print(f"Each of {args.people} pays {total // args.people} cents")
