+++
key = "update"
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
# Changing values with UPDATE

## Concept

`UPDATE` changes values in rows that are already there. `SET` says which column gets which new value, and `WHERE` says which rows change:

```sql
UPDATE classes
SET minutes = minutes + 15
WHERE name = 'Yoga';
```

The new value can be worked out from the old one: `minutes + 15` reads each row's own `minutes` and adds 15. So one statement changes every matching row correctly, whatever each row held. Change several columns at once with commas: `SET minutes = 60, price = 22.0`.

**Without a `WHERE`, every row changes.** `UPDATE classes SET price = 0;` makes every class free. A good habit: write the `WHERE` as a `SELECT` first, **Run** it, and check that it picks the rows you mean.

## Example

The café takes 50 cents off its dearer teas, the ones over $5:

```sql
UPDATE items
SET price = price - 0.5
WHERE category = 'tea' AND price > 5;
SELECT name, price
FROM items
WHERE category = 'tea';
```

Press **Run** to try statements like these. Output:

```
      name         price
-----------------  -----
English breakfast    4.5
Peppermint tea       4.5
Chai latte           5.0
Matcha latte         5.5
```

## Try it

Coffee beans cost more this month. In `script.sql`, raise the price of **every coffee** by 50 cents, with one `UPDATE` that works each new price out from the old one. Every other item keeps its price.

Add a `SELECT` to see the coffee prices afterwards, press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Prices are in dollars, so 50 cents is `0.5`. Pick the coffees with a `WHERE` on `category`.

## Check

The check runs the whole file on a fresh copy of the café data, then reads `items`: each of the six coffees must cost 50 cents more than before (5.5, 5.0, 5.5, 5.5, 6.0 and 4.5), every other item must be unchanged, and there must still be 19 items. Then it runs the file again with the Piccolo's price changed beforehand, and the Piccolo must still go up by exactly 50 cents: new prices typed in one by one (`SET price = 5.5 WHERE item_id = 1`, …) fail there with "work each new price out from the old one". `price + 0.5`, `0.5 + price`, `price + 0.50`, `WHERE category = 'coffee'`, `WHERE item_id IN (1, 2, 3, 4, 5, 6)`, `WHERE category IN ('coffee')` and an extra `SELECT` pass. Mistakes, each with its own line: no `WHERE` (every price rises), `price = 0.5` (each coffee costs 50 cents), `price + 50` (cents), and a `WHERE` on the wrong category.
