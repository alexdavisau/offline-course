+++
key = "what-is-filtering"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "\"less than 5\" leaves out 5 itself. Test each row on its own."
+++
# What filtering is

## Concept

Most questions are about some rows, not all of them: "which items are cheap?", "which orders were paid in cash?". **Filtering** answers them. You give a **condition**, a test such as "price is less than 5", and the database tries it on every row, one row at a time:

- if the test is true for that row, the row is kept;
- if it's false, the row is left out.

Filtering never changes a row and never removes columns. Each row is either in the result, exactly as it was, or not in it at all.

Watch the edges. "Less than 5" is false for 5 itself, so a row whose price is exactly 5 is left out.

## Example

The `pets` table again, with an age column:

| name | kind | age |
|---|---|---|
| Biscuit | dog | 7 |
| Pepper | cat | 2 |
| Mango | bird | 4 |
| Rex | dog | 4 |

Keep the rows where **age is more than 4**. Test each row: Biscuit, 7, kept. Pepper, 2, left out. Mango, 4, left out, because 4 isn't more than 4. Rex, 4, left out too.

The result is one row:

| name | kind | age |
|---|---|---|
| Biscuit | dog | 7 |

## Try it

Predict the result. Here's the `snacks` table:

| name | category | price |
|---|---|---|
| Scone | baked | 4.5 |
| Brownie | baked | 5 |
| Fruit cup | fresh | 6 |
| Lamington | baked | 4 |
| Cheese plate | fresh | 12 |
| Muesli bar | baked | 3 |

Keep the rows where **price is less than 5**. How many rows are left?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: Scone, Lamington and Muesli bar. 4 is the likely mistake, from keeping the Brownie, whose price is exactly 5.
