+++
key = "critical-data-elements"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)\s*(\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?|\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?|\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?|\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?|\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?|\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?)'''
match = "regex"
hint = "for each column ask: if it were wrong, would the monthly sales figure be wrong? Only those count."
+++
# Critical data elements

## Concept

Some columns matter far more than others. A **critical data element** (CDE) is a column that a key decision, an important report or a legal duty depends on.

CDEs get the most care: the tightest standards, the most controls and a named steward.

The test for each column: **if this were wrong, which important thing would be wrong too?** If the answer is "nothing much", it isn't critical.

Keep the list short. If everything is critical, nothing is: care spread over every column is care given to none.

(In Alation, these are *critical data elements (CDEs)*.)

## Example

A vet clinic sends the council a monthly count of vaccinations by type. The report reads two columns:

- `vaccinations.vaccine_type`: which vaccine was given;
- `vaccinations.given_on`: which month it falls in.

Those two are CDEs for that report. `owners.phone` and `animals.colour` matter for other jobs, but a mistake in them can't change the count.

## Try it

The Finance team's **monthly sales figure** is the café's takings for each month: each order's quantity times its item's price, added up over the orders placed in that month.

Six of the café's columns:

- **(a)** `orders.quantity`
- **(b)** `items.price`
- **(c)** `orders.ordered_at`
- **(d)** `customers.suburb`
- **(e)** `items.category`
- **(f)** `staff_rosters.shift_date`

Which of them does the monthly sales figure depend on? Type their letters, in any order.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the letters a, b and c in any order (also accepted: "a, b, c", "c b a", "(a), (b) and (c)", "a/b/c", "abc", capitals). All six ("if everything is critical…"), two of the three, any set with d (suburb) or e (category), and hedged answers such as "a, b or c" fail.
