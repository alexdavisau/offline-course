import ast
import os
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

FILES = [
    "library\npool\nlibrary\nmarket\npark\n",
    "gym\n",
    "  beach \ncinema  \n",
    "zoo\nmuseum\nzoo",
]

fails = []
if not checkkit.has_node(path, ast.With):
    fails = ['open the file with a with block: with open(filename, encoding="utf-8") as f:']
else:
    with tempfile.TemporaryDirectory() as tmp:
        for i, text in enumerate(FILES):
            name = os.path.join(tmp, f"visits{i}.txt")
            with open(name, "w", encoding="utf-8") as f:
                f.write(text)
            places = [line.strip() for line in text.splitlines()]
            label = f"with a file holding {text!r}"
            m = checkkit.load_with(path, {"filename": name}, label)
            fails = checkkit.expect_values(m, {"places": places, "count": len(places)})
            if fails:
                fails = [f"{label}, {fails[0]}"]
                break
checkkit.report(fails)
