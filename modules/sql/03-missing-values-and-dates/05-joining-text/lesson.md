+++
key = "joining-text"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [
  ["Mia Thompson (Newtown)"],
  ["Oliver Nguyen (Glebe)"],
  ["Sam Lee (Marrickville)"],
  ["Aisha Rahman (Enmore)"],
  ["Jack O'Brien (Newtown)"],
  ["Priya Natarajan (Stanmore)"],
  ["Lucas Rossi (Camperdown)"],
  ["Noah Williams (Erskineville)"],
  ["Sam Lee (Glebe)"],
  ["Chloe Martin (Newtown)"],
  ["Ethan Brown (Marrickville)"],
  ["Zara Ali (Enmore)"],
  ["Leo Fischer (Glebe)"],
  ["Hamish Campbell (Stanmore)"],
  ["Isla Chen (Newtown)"],
  ["Mateo Garcia (Erskineville)"],
  ["Hana Sato (Camperdown)"],
  ["Tom Davies (Marrickville)"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Joining text

## Concept

`||` (two upright bars) joins pieces of text into one:

```sql
name || ' - ' || category
```

turns `Iced coffee` and `cold drinks` into `Iced coffee - cold drinks`.

- Write fixed text in single quotes, **including any spaces**: nothing is added between the pieces for you.
- A number joins in as its digits: `'Order ' || order_id` gives `Order 7`.
- If any piece is NULL, the whole result is NULL, just as with arithmetic. Leave those rows out with `IS NOT NULL`, or swap the NULL for a stand-in with `COALESCE` first.

## Example

```sql
SELECT name || ' - ' || category
  AS label
FROM items
WHERE category = 'cold drinks';
```

Output:

```
             label
--------------------------------
Iced coffee - cold drinks
Fresh orange juice - cold drinks
Lemon lime bitters - cold drinks
```

## Try it

The café is printing name badges. In `query.sql`, make **one column** for each customer, written like `Mia Thompson (Newtown)`: the `name`, a space, then the `suburb` in brackets. Leave out the customers whose suburb isn't recorded.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The space goes inside the quotes, with the bracket: `' ('`. A customer with no suburb gives NULL for the whole badge, so filter them out.

## Check

The query must return one column: the 18 customers who have a suburb, each as `name (suburb)`, in any row order. Spaces around `||` and an alias don't matter. Leaving the NULL rows in (20 rows), a missing space, or two separate columns fail.
