+++
key = "define-and-scope"
work_area = "answer"
project = true
builds_on = ["grain", "what-is-a-metric", "one-name-one-definition", "definition-fields", "what-is-a-data-product", "product-contract", "product-scope"]

[check]
type = "answers"

[[check.items]]
label = "Part left blank in the draft"
match = "regex"
expected = '''(?i)(the\s+)?(data\s+)?source(\s+(line|field|part|table))?'''
hint = "look for the line with nothing written after it."

[[check.items]]
label = "Owner (a person's name)"
match = "regex"
expected = '''(?i)ana(\s+costa)?|(ms\.?\s+)?costa'''
hint = "a team or an inbox can't answer for a number. Who decides how the café counts its customers?"

[[check.items]]
label = "Weekly active customers, 2 to 8 March"
match = "number"
expected = "3"
hint = "count customers, not orders, and only orders placed Monday 2 to Sunday 8 March."

[[check.items]]
label = "Finance's count of active customers"
match = "number"
expected = "4"
hint = "Finance's recipe is different: count the open accounts."

[[check.items]]
label = "Assets in the product (letters)"
match = "regex"
expected = '''(?i)\s*(\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?g\)?|\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?g\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?|\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?g\)?|\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?g\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?|\(?g\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?|\(?g\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?c\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?)'''
hint = "the purpose needs who ordered when, each customer's suburb, and the metric. Leave out anything retired, personal or unrelated."

[[check.items]]
label = "Freshness promise to make (1, 2 or 3)"
match = "regex"
expected = '''(?i)(promise\s+)?(no\.?\s*|number\s+)?#?\s*(2|two)'''
hint = "a promise needs a time you can check, and it has to suit the person reading the numbers."

[[check.items]]
label = "Stretch: gap between the two counts"
match = "number"
expected = "1"
optional = true
hint = "subtract one team's count from the other's."
+++
# Project: define and scope a metric

## Concept

This is the chapter's project. There's no new idea in it. You'll take a half-finished metric definition for the café, fix it, work out its number on a sample, and decide what goes in the data product that serves it, and what it promises. (In Alation, this package is a *data product*.)

## Example

A gym's draft definition of "Late cancellations" has "Owner: the front desk inbox". Its contacts are Kim Park, the fitness manager, who decides how classes are measured; the front desk inbox; and the coaches. One box filled in:

| Box | Answer |
|---|---|
| Owner (a person's name) | Kim Park |

## Try it

Ben, a barista, wrote this draft:

- **Name:** Weekly active customers
- **Formula:** the number of customers who placed at least one order in the period
- **Source:**
- **Period:** each week, Monday to Sunday
- **Owner:** the data team

The café's contacts:

- **Ana Costa**, café manager: decides how the café counts its customers;
- **Ben Ito**, barista: wrote the draft;
- **data-team@**: a shared inbox;
- **the Finance team**.

A sample from the café's `orders` table:

| order_id | customer_id | placed |
|---|---|---|
| 7101 | 3 | Mon 2 Mar |
| 7102 | 10 | Tue 3 Mar |
| 7103 | 3 | Wed 4 Mar |
| 7104 | 1 | Sat 7 Mar |
| 7105 | 11 | Mon 9 Mar |

A sample from the café's `customers` table:

| customer_id | name | suburb | account |
|---|---|---|---|
| 1 | Mia Thompson | Newtown | open |
| 3 | Sam Lee | Marrickville | open |
| 10 | Sam Lee | Glebe | closed |
| 11 | Chloe Martin | Newtown | open |
| 14 | Leo Fischer | Glebe | open |

Finance also says "active customers", but means customers with an **open account**.

The product's purpose: "**weekly active customers, by suburb**". The candidate assets:

- **(a)** `orders`: one row per order, with the customer and the date;
- **(b)** `order_items`: one row per order line;
- **(c)** `customers`: one row per customer, with suburb;
- **(d)** `customer_email_list`: names and emails, for marketing;
- **(e)** `orders_2019_backup`: an old copy of `orders`, no longer updated;
- **(f)** `items`: the menu;
- **(g)** the "Weekly active customers" metric;
- **(h)** `staff_rosters`: who works which shift.

Ana reads the numbers at 8:00 every Monday. The week's orders finish loading by about 6:30 on Monday. The freshness promises on offer:

1. "Refreshed sometime on Monday."
2. "Refreshed by 7:00 every Monday."
3. "Refreshed by 10:00 every Monday."

Fill in the boxes: the part of the draft left blank, the owner it should name, the metric's number for the week of Monday 2 to Sunday 8 March, Finance's count, the letters of the assets that belong in the product, and the number of the promise to make.

**Stretch goal:** by how many customers do the two "active" counts differ? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the weekly count, write down each customer id that ordered inside the week, once each.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals:

- source (also the source, source line); period, owner and formula fail;
- Ana Costa (also Ana, Costa); the data team, Ben Ito and Finance fail;
- the number 3: customers 3, 10 and 1 (4 orders, one customer twice; order 7105 is next week);
- the number 4: customers 1, 3, 11 and 14 have open accounts;
- the letters a, c and g in any order, with or without commas, brackets or "and"; any extra or missing letter fails;
- promise 2 (also 2, two, "promise 2"); 1 and 3 fail;
- stretch: the number 1.

It draws on: Grain: what one row means; What a metric is; One name, one definition; The parts of a definition; What a data product is; A product's promises; and What goes in a product.
