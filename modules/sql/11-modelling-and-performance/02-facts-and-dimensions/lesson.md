+++
key = "facts-and-dimensions"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "the fact table is the one that gains a row every time something happens: a check-in. The tables that describe who and what are dimensions."
+++
# Facts and dimensions

## Concept

Databases built for reports often sort their tables into two kinds:

- A **fact** table records events: one row each time something happens. It holds the numbers you add up, called **measures**, and keys pointing at whatever the event involved. It grows all the time.
- A **dimension** table describes the things events involve: who, what, where. It holds the words you group and filter by, and changes slowly.

In the café, `orders` is the fact table: a row per order line, with `quantity` as its measure. `customers` and `items` are dimensions: you group sales by suburb, or by category, through them.

Drawn out, the fact table sits in the middle with a dimension at the end of each key, like the points of a star, so this layout is called a **star schema**. Most report queries have the same shape: start from the facts, join out to the dimensions, then group.

## Example

Takings by category, in that shape:

```sql
SELECT i.category, SUM(o.quantity * i.price) AS takings
FROM orders AS o
JOIN items AS i ON o.item_id = i.item_id
GROUP BY i.category;
```

`orders` gives the measure, `items` gives the word to group by.

## Try it

Predict the result. A gym's database has four tables:

- `visits`: one row each time a member checks in, with the member's id, the class's id and the minutes they stayed;
- `members`: one row per member, with their name and suburb;
- `classes`: one row per class, with its name and the instructor's id;
- `instructors`: one row per instructor, with their name.

How many of the four are dimension tables?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3 (number words such as "three" pass): `members`, `classes` and `instructors`; `visits` is the fact table. 1 and 4 fail, with the hint line.
