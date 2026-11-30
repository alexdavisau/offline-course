+++
key = "reading-a-plan"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "a primary key is always quick to look up, so customer_id in customers and order_id in orders are both SEARCHes. orders has no index on customer_id yet."
+++
# Reading a query plan

## Concept

Before it runs a query, SQLite decides **how**: which table to read first, and whether to read it all or jump to the rows it needs. That decision is the **query plan**, and you can ask to see it by putting `EXPLAIN QUERY PLAN` in front of a `SELECT`:

```sql
EXPLAIN QUERY PLAN
SELECT * FROM orders WHERE customer_id = 7;
```

The query isn't run; you get its plan instead, one row per step. In Run's output, the last column, `detail`, is the one to read (the numbers before it say how the steps nest):

| `detail` starts with | It means |
|---|---|
| `SCAN orders` | read every row of `orders` |
| `SEARCH orders USING INDEX ...` | jump to the rows through an index |
| `SEARCH orders USING INTEGER PRIMARY KEY` | jump to the row through the table's key |

A `SCAN` of a small table is fine. A `SCAN` of a big table, inside a query that runs often, is what an index is for.

## Example

Two plans on the café's data, as they read in the `detail` column:

| Query | `detail` |
|---|---|
| `SELECT * FROM items WHERE item_id = 3` | `SEARCH items USING INTEGER PRIMARY KEY (rowid=?)` |
| `SELECT * FROM items WHERE price > 6` | `SCAN items` |

Try them: put `EXPLAIN QUERY PLAN` in front of a query in any SQL lesson's file and press **Run**.

## Try it

Predict the result. On the café's data as it comes, with no indexes added, which one of these does SQLite answer with a `SCAN`?

1. `SELECT * FROM customers WHERE customer_id = 7`
2. `SELECT * FROM orders WHERE order_id = 40`
3. `SELECT * FROM orders WHERE customer_id = 7`

Type the query's number (1, 2 or 3) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3 (number words such as "three" pass): `customer_id` is the key of `customers`, but not of `orders`, which has no index on it yet. 1 and 2 (both looked up by their table's key) fail, with the hint line.
