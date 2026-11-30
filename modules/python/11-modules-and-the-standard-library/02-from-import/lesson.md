+++
key = "from-import"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Other ways to import: from and as

## Concept

`import math` loads the module, and you use its names with the module's name in front: `math.ceil(x)`. Two other forms change how you write them:

- `from math import ceil, floor` brings just those names in, so you write `ceil(x)`. Good when you use a few names a lot.
- `import statistics as stats` gives the module a shorter name: `stats.mean(x)`.

`math.ceil` rounds **up** to a whole number (`ceil(2.1)` is 3), and `math.floor` rounds down. `statistics.median` gives the middle value of a list, once it's sorted.

Imports go at the top of the file, so a reader sees at once what the program uses.

## Example

```python
from math import floor
import statistics as stats

times = [41, 38, 52, 45]
print(floor(stats.mean(times)))
print(stats.median(times))
```

Output:

```
44
43.0
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `guests = 23`, `per_table = 6` and `ages`, a list of the guests' ages. Using `from math import ceil` and the `statistics` module, make:

1. `tables`: how many tables are needed so everyone has a seat, a whole number (`ceil` of the guests divided by the seats per table);
2. `middle_age`: the median of `ages`.

Press **Run**, then **Check**. The check also tries other numbers. Press **Reset** to go back to the starting file.

## Hint

`guests / per_table` is a decimal such as 3.83; `ceil` turns it into the whole number above it.

## Check

The check runs `main.py` with other values for `guests`, `per_table` and `ages` (including guests that fill the tables exactly, and an even number of ages), and `tables` must be the whole number (`int`) of tables and `middle_age` the median. The file must use `from math import ceil`. No message shows a right value.
