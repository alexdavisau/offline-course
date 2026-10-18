+++
key = "what-is-fan-out"
work_area = "answer"

[check]
type = "answer"
expected = "20"
match = "number"
hint = "every one of his order rows is paired with every one of his address rows: multiply, don't add."
+++
# Why joins can multiply rows

## Concept

A join returns one row for every **pair** of rows whose keys match. When one member has many loans, joining `members` to `loans` gives that member one row per loan, which is what you want.

Trouble starts when you join a second "many" table on the same key. Each of the member's loans is paired with each of the member's phone numbers, so a member with 3 loans and 2 phone numbers comes back as 3 × 2 = 6 rows.

This is called **fan-out**, and it's silent: the query runs without an error, and the numbers are simply too big. Adding up the loans over those 6 rows would count every loan twice.

## Example

Mia Thompson (customer 1) has 5 order lines and 2 address rows, her home and her work address. This join pairs each order with each address:

```sql
SELECT o.order_id, a.kind
FROM orders AS o
JOIN addresses AS a
  ON o.customer_id = a.customer_id
WHERE o.customer_id = 1;
```

It returns **10** rows for Mia: every order twice, once with `home` and once with `work`.

## Try it

Predict the result. Ethan Brown (customer 12) has 10 order lines. Here are his rows in `addresses`, the same home address entered twice:

| address_id | customer_id | kind | suburb | postcode | updated_at |
|---|---|---|---|---|---|
| 7 | 12 | home | Marrickville | 2204 | 2025-12-12 |
| 8 | 12 | home | Marrickville | 2204 | 2025-12-12 |

You join `orders` to `addresses` on `customer_id`. How many rows come back for Ethan? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 20 (number words such as "twenty" pass): 10 order rows, each paired with 2 address rows. 12 (adding), 10 and 2 fail.
