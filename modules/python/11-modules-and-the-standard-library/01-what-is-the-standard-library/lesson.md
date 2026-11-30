+++
key = "what-is-the-standard-library"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Which of these programs needs something installed on top of Python before it will run?"
hint = "the modules that come with Python are the standard library. Which of these imports isn't one of them?"

[[check.items.options]]
text = "one that starts `import csv` to read a spreadsheet export"

[[check.items.options]]
text = "one that starts `import datetime` to work out a due date"

[[check.items.options]]
text = "one that starts `import requests` to fetch a web page"
correct = true
why = "`requests` is a third-party package: it comes from the Python Package Index, so it has to be installed (with `pip`) before `import requests` works."

[[check.items.options]]
text = "one that starts `from collections import Counter` to count votes"
+++
# What the standard library is

## Concept

Every Python comes with a large set of modules, ready to import: `csv`, `json`, `datetime`, `math`, `pathlib`, `argparse` and a few hundred more. Together they're the **standard library**. If a program imports only these, it runs on any computer with Python, with nothing else to install.

Other people's modules, called **packages**, are published on the Python Package Index (PyPI) and installed with a tool called `pip`. There are hundreds of thousands, and some are very good, but each one has to be installed before `import` can find it, and each is code from someone else that you're choosing to trust.

This course uses the standard library only. The list of its modules, with their documentation, is at `docs.python.org`, under "Library reference".

## Example

```python
import math
import statistics

print(math.sqrt(81))
print(statistics.median([3, 9, 4]))
```

Output:

```
9.0
4
```

Both modules come with Python. A program that started `import numpy` would stop with `ModuleNotFoundError: No module named 'numpy'` on a computer where nobody had installed it.

## Try it

Pick the program that needs something installed before it will run, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer is the `import requests` program: `requests` is a third-party package from PyPI. `csv`, `datetime` and `collections` are all in the standard library.
