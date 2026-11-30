+++
key = "normalisation"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "in the wide table, Mia's suburb is written out again on every one of her order lines, and each copy has to change. Count her lines."
+++
# Each fact once: normalisation

## Concept

The café could have kept everything in one wide table, one row per order line, with the customer's details copied onto each:

| order_id | customer | suburb | item | quantity |
|---|---|---|---|---|
| 17 | Mia Thompson | Newtown | Blueberry muffin | 1 |
| 21 | Mia Thompson | Newtown | Latte | 2 |
| 34 | Oliver Nguyen | Glebe | Flat white | 1 |

It's easy to read, but every copy is a chance for a mistake. When Mia moves, every one of her rows has to change; miss one and the table says two different things. A customer with no orders can't be stored at all, and deleting someone's last order forgets them too.

**Normalisation** is designing tables so that each fact is stored **once**. A customer's suburb lives in one row of `customers`; an order line holds only `customer_id`, the key that points there. A join (from **Joining two tables**) puts the pieces back together whenever you need them side by side.

That's how the café's tables are built: `customers`, `items` and `orders`, linked by their keys.

## Example

Mia's suburb, in the café's real tables:

```sql
UPDATE customers SET suburb = 'Glebe' WHERE customer_id = 1;
```

One row changes, and every query that joins `orders` to `customers` sees her new suburb at once.

## Try it

Predict the result. Mia Thompson has 5 order lines. Suppose the café used the wide table above, with the suburb on every order line, and Mia moved to Glebe.

How many rows of the wide table would have to change?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5 (number words such as "five" pass): one copy of the suburb on each of her order lines. 1 (as in the café's real tables) fails, with the hint line.
