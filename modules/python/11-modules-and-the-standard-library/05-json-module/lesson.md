+++
key = "json-module"
work_area = "editor"
editable = ["main.py", "bills.json"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Reading and writing JSON

## Concept

**JSON** is a text format for data, used by most web services and many settings files. It looks a lot like Python:

| JSON | Python |
|---|---|
| `{"a": 1}`, an object | a dict |
| `[1, 2]`, an array | a list |
| `"text"` (double quotes only) | a str |
| `12`, `4.5` | an int, a float |
| `true`, `false`, `null` | `True`, `False`, `None` |

The `json` module turns one into the other:

- `json.load(f)` reads an open file and gives back the Python value; `json.loads(text)` does the same from text.
- `json.dumps(value)` gives the value back as JSON text; `json.dump(value, f)` writes it to an open file.

## Example

```python
import json

text = '{"name": "Kiama", "visits": [3, 5]}'
trip = json.loads(text)
print(trip["visits"][1])
print(json.dumps({"ok": True, "missing": None}))
```

Output:

```
5
{"ok": true, "missing": null}
```

## Try it

Your lesson folder has `bills.json`, a list of bills, each an object with a `place` and its `cents`:

```json
[
  {"place": "Bakery", "cents": 1250},
  {"place": "Grocer", "cents": 4380},
  {"place": "Bakery", "cents": 960}
]
```

`main.py` starts with `filename = "bills.json"`. Read the file with `json.load`, then make:

1. `count`: how many bills there are, and `total`: their cents added up (both whole numbers);
2. `summary`: JSON text, made with `json.dumps`, of an object with the keys `count` and `total`.

Press **Run**, then **Check**. The check also tries other files. Press **Reset** to go back to the starting files.

## Hint

After `json.load`, the bills are a list of dicts: loop over them and read `bill["cents"]`.

## Check

The check runs `main.py` with `filename` pointing at other JSON files (one bill, no bills, five bills), and `count` and `total` must be whole numbers (`int`) that match. `summary` must be text that reads back, as JSON, to exactly `{"count": …, "total": …}`; its spacing and key order don't matter. No message shows a right value.
