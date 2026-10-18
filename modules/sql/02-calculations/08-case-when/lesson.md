+++
key = "case-when"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [4, "small"],
  [6, "small"],
  [30, "small"],
  [36, "small"],
  [41, "big"],
  [49, "small"],
  [50, "small"],
  [52, "small"],
  [54, "small"],
  [55, "big"],
  [62, "big"],
  [68, "small"],
  [76, "small"],
  [87, "small"],
  [90, "small"],
  [95, "small"],
  [99, "small"],
  [105, "small"],
  [118, "big"],
  [123, "small"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Choosing a value with CASE

## Concept

`CASE` makes a column whose value depends on a condition, worked out for each row:

```sql
CASE WHEN price < 5 THEN 'cheap'
     ELSE 'dear'
END
```

- `WHEN` is followed by a condition, written as in a `WHERE`;
- `THEN` gives the value for rows where it's true;
- `ELSE` gives the value for every other row;
- `END` closes it.

For more than two choices, add more `WHEN … THEN` lines. They're tried from the top, and the **first** true one wins:

```sql
CASE WHEN price < 5 THEN 'cheap'
     WHEN price < 7 THEN 'middle'
     ELSE 'dear'
END
```

A price of 4 is `cheap`, even though it's also under 7.

## Example

```sql
SELECT name,
  CASE WHEN category = 'food'
       THEN 'eat'
       ELSE 'drink'
  END AS kind
FROM items
WHERE price >= 7;
```

Output:

```
          name            kind
------------------------  -----
Iced coffee               drink
Ham and cheese croissant  eat
Avocado toast             eat
Bacon and egg roll        eat
Almond croissant          eat
```

## Try it

The café wants to spot big cash orders. In `query.sql`, show every order paid by `cash` with two columns: its `order_id`, and a column that says `big` when the `quantity` is 3 or more, or `small` otherwise (small letters).

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

"3 or more" includes 3 itself: check whether you used `>` or `>=`. Text values such as `'big'` need single quotes.

## Check

The query's rows must be the 20 cash orders, each with `big` (orders 41, 55, 62 and 118) or `small`, in any row order and either column order. Writing the condition the other way round (`WHEN quantity < 3 THEN 'small' ELSE 'big'`) passes. `> 3` and capitals in the words fail on the values.
