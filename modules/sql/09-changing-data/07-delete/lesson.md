+++
key = "delete"
work_area = "editor"
editable = ["script.sql"]

[check]
type = "python"
script = "check.py"
args = ["q1"]
timeout_secs = 15

[run]
sql = "script.sql"
seed = "../../_data/cafe.sql"
+++
# Removing rows with DELETE

## Concept

`DELETE FROM` removes whole rows. The `WHERE` says which ones:

```sql
DELETE FROM classes
WHERE minutes < 30;
```

There's no column list: a row goes completely, or stays. To empty one value but keep the row, use `UPDATE … SET col = NULL` instead.

As with `UPDATE`, **a `DELETE` without a `WHERE` removes every row**, and a real database has no undo. Write the `WHERE` as a `SELECT` first, **Run** it, and check it picks only the rows you mean. Then swap `SELECT …` for `DELETE`.

Pick rows by what makes them belong, such as a date or a category, rather than by typing in their ids. The rule still works when there are rows you haven't seen.

## Example

The café drops every menu item nobody has ordered, picked with a subquery (from **A list that comes from a query**):

```sql
DELETE FROM items
WHERE item_id NOT IN (
  SELECT item_id FROM orders
);
SELECT COUNT(*) AS items_left FROM items;
```

Press **Run** to try statements like these. One item had never been ordered:

```
items_left
----------
        18
```

## Try it

On the first morning, 2 March 2026, the till was left in training mode until 9:00, so every order line rung up **before 9:00 that day** was practice, not a sale. In `script.sql`, delete those order lines from `orders`, and nothing else.

Add a `SELECT` to check what's left, press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`ordered_at` is text such as `2026-03-02 08:15`, and text in this shape sorts in time order, so `ordered_at < '2026-03-02 09:00'` picks everything before 9:00 that morning.

## Check

The check runs the whole file on a fresh copy of the café data, then reads `orders`: none of its lines may be from before 2026-03-02 09:00, and every later line must still be there (122 of the 124; the two practice lines are orders 1 and 2, both walk-ins at 07:07 and 07:11). Then it runs the file again with another practice line added beforehand (at 08:15 that morning), which must go too: deleting by id (`WHERE order_id IN (1, 2)`) fails there with "delete the lines by when they were rung up". `ordered_at < '2026-03-02 09:00'`, `<= '2026-03-02 08:59'`, `date(ordered_at) = '2026-03-02' AND time(ordered_at) < '09:00'`, `ordered_at BETWEEN '2026-03-02' AND '2026-03-02 09:00'` and an extra `SELECT` pass. Mistakes, each with its own line: no `WHERE` (every line goes), deleting the whole of 2 March, deleting the walk-ins (`customer_id IS NULL`), and a `WHERE` that keeps the practice lines (`> '2026-03-02 09:00'`).
