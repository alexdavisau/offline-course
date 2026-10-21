import os
import sys

src = open(os.path.join(os.environ["WORK_DIR"], "main.py")).read()
if 'name = "Sam"' in src:
    sys.exit(0)
print("set name to \"Sam\"")
sys.exit(1)
