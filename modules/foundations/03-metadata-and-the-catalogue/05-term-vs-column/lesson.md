+++
key = "term-vs-column"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "count the different meanings, not the columns."
+++
# A term is a meaning, a column is a place

## Concept

A **business term** is a meaning, defined once: "member churn", say, with its definition. A **column** is a physical place where data sits.

One term can link to many columns, in different tables and systems. The term holds no data itself; it says what the data in those columns means.

So define each meaning once, and link it to every column that holds it. Don't make a second copy of the definition for each column: copies drift apart. (In Alation, a meaning is written down as a *term*, and a *glossary* is a collection of terms.)

## Example

At a gym, the term "**active member**" (visited in the last 30 days) links to `members.status` and to `visits.visit_date`: one term, two columns.

## Try it

Four columns in the café's systems:

| Column | Where | What it holds |
|---|---|---|
| `aov` | sales mart | average order value |
| `avg_order_value` | finance table | average order value |
| `order_count` | sales mart | number of orders |
| `orders_n` | an old extract | number of orders |

How many business terms should the café define for them? Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (also accepted: two, 2 terms): one for average order value and one for number of orders. 4 (one per column), 1 and 3 fail.
