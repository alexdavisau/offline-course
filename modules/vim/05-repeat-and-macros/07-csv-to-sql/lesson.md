+++
key = "csv-to-sql"
work_area = "neovim"
editable = ["menu.csv"]
project = true
builds_on = ["save-and-quit", "find", "undo-redo", "repeat", "what-is-a-macro", "record-a-macro", "macro-counts", "normal-on-lines", "macro-is-a-register"]

[check]
type = "criteria"

[[check.items]]
name = "every line is an INSERT"
[check.items.check]
type = "python"
script = "check.py"
args = ["inserts"]

[[check.items]]
name = "values quoted and in order"
[check.items.check]
type = "python"
script = "check.py"
args = ["values"]

[[check.items]]
name = "SQLite can run it"
[check.items.check]
type = "python"
script = "check.py"
args = ["runs"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "menu.csv"
expected = """
INSERT INTO items VALUES (20, 'Hot chocolate', 'coffee', 5.50);
INSERT INTO items VALUES (21, 'Iced tea', 'cold drinks', 5.50);
INSERT INTO items VALUES (22, 'Spiced chai', 'tea', 5.00);
INSERT INTO items VALUES (23, 'Green tea', 'tea', 4.50);
INSERT INTO items VALUES (24, 'Lemon tart', 'food', 6.50);
INSERT INTO items VALUES (25, 'Cheese scone', 'food', 4.50);
INSERT INTO items VALUES (26, 'Fruit toast', 'food', 5.00);
INSERT INTO items VALUES (27, 'Turkish eggs', 'food', 17.50);
INSERT INTO items VALUES (28, 'Granola bowl', 'food', 13.00);
INSERT INTO items VALUES (29, 'Short black', 'coffee', 4.00);
INSERT INTO items VALUES (30, 'Magic', 'coffee', 5.00);
INSERT INTO items VALUES (31, 'Flat white decaf', 'coffee', 5.50);
INSERT INTO items VALUES (32, 'Soy latte', 'coffee', 5.50);
INSERT INTO items VALUES (33, 'Banana smoothie', 'cold drinks', 8.00);
INSERT INTO items VALUES (34, 'Ginger beer', 'cold drinks', 5.00);
INSERT INTO items VALUES (35, 'Earl grey', 'tea', 4.50);
INSERT INTO items VALUES (36, 'Brownie', 'food', 5.50);
INSERT INTO items VALUES (37, 'Toastie', 'food', 9.50);
INSERT INTO items VALUES (38, 'Porridge', 'food', 11.00);
INSERT INTO items VALUES (39, 'Affogato', 'coffee', 7.00);
"""
+++
# Project: CSV to SQL

## Concept

This is the chapter's project. There's no new idea in it: you'll record one macro and let it do twenty lines of work.

`menu.csv` holds twenty new menu items as comma-separated values: an id, a name, a category and a price on each line. A database wants them as SQL `INSERT` statements, one per item, like the ones in the SQL course's **Adding rows with INSERT** (you don't need to have done it). Every line needs the same changes, and the names are different lengths: a job for a macro.

## Example

One line of a different file, `7,Kai,34`, turned into `add(7, 'Kai', 34);` by one recording, with the cursor anywhere on the line:

| You press | The line afterwards |
|---|---|
| `qa`, `0`, `i`, type `add(`, `Esc` | `add(7,Kai,34` |
| `f,`, `a`, type ` '` (a space and a quote), `Esc` | `add(7, 'Kai,34` |
| `f,`, `i`, type `'`, `Esc` | `add(7, 'Kai',34` |
| `l`, `a`, type ` ` (a space), `Esc` | `add(7, 'Kai', 34` |
| `A`, type `);`, `Esc`, `j`, `q` | `add(7, 'Kai', 34);`, and the recording stops on the next line |

Then a count plays it down the rest of the file.

## Try it

Turn every line of `menu.csv` into an `INSERT` statement. The first line, `20,Hot chocolate,coffee,5.50`, becomes:

```
INSERT INTO items VALUES (20, 'Hot chocolate', 'coffee', 5.50);
```

and every other line the same way: `INSERT INTO items VALUES (` at the start, a comma and a space between the values, the name and the category in single quotes, the id and the price as they are, and `);` at the end. Record a macro on line 1, then play it on the other nineteen.

Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

Move with `f,` from comma to comma, never with `l` counts: the names are all different lengths. If the macro goes wrong on a later line, `u` it, look at the register with `"ap`, and record again.

## Check

Four named goals, each checked on its own:

- **every line is an INSERT:** still 20 lines, each starting `INSERT INTO items VALUES (` and ending `);`.
- **values quoted and in order:** each line's values read `id, 'name', 'category', price`, one space after each comma, and match that line of the starter.
- **SQLite can run it:** Python's `sqlite3` runs the whole file against an empty `items` table, and it adds 20 rows.
- **file matches the target exactly:** `menu.csv` is the 20 lines above.

Spaces at the end of a line, and blank lines at the end of the file, are ignored. The check sees only the saved file, so `:%normal @a`, `:%s` with groups, or typing also pass: the macro is there so you type the change once.

It draws on: Typing, saving and quitting; Finding a character on a line; Undo and redo; Repeating a change with .; What a macro is; Recording and playing a macro; Playing it again: @@ and counts; Normal keys on many lines: :normal; and A macro is just a register.
