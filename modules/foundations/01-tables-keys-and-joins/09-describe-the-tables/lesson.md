+++
key = "describe-the-tables"
work_area = "answer"
project = true
builds_on = ["what-is-a-table", "grain", "primary-key", "foreign-key", "join-result", "fan-out"]

[check]
type = "answers"

[[check.items]]
label = "Grain of orders: one row per…"
match = "regex"
expected = '''(?i)((one\s+)?row\s+per\s+|per\s+)?(an?\s+|each\s+|one\s+|1\s+)?orders?'''
hint = "choose customer, order or order line. How many rows does each order have in orders?"

[[check.items]]
label = "Grain of order_items: one row per…"
match = "regex"
expected = '''(?i)((one\s+)?row\s+per\s+|per\s+)?(an?\s+|each\s+|one\s+|1\s+)?(((order|item|product)[\s_-]+)?lines?([\s_-]+items?)?(\s+(on|of|in)\s+(an?\s+|the\s+)?orders?)?|line[\s_-]+items?)'''
hint = "choose customer, order or order line. Order 7001 has three rows here: what does each one stand for?"

[[check.items]]
label = "Primary key of customers"
match = "regex"
expected = '''(?i)(the\s+)?[`"']?(customers\.)?(customer[\s_-]?)?id[`"']?(\s+column)?'''
hint = "which column has no repeats and no blanks? Names can repeat."

[[check.items]]
label = "Primary key of order_items (two columns)"
match = "regex"
expected = '''(?i)(the\s+)?(both\s+)?\(?\s*([`"']?(order_items\.)?order[\s_-]?id[`"']?\s*(,\s*and|,|\+|&|/|;|and|plus|with)?\s*[`"']?(order_items\.)?line[\s_-]?(no|num|number)[`"']?|[`"']?(order_items\.)?line[\s_-]?(no|num|number)[`"']?\s*(,\s*and|,|\+|&|/|;|and|plus|with)?\s*[`"']?(order_items\.)?order[\s_-]?id[`"']?)\s*\)?(\s+(together|combined))?'''
hint = "no single column is unique on its own here. Which two columns, taken together, never repeat?"

[[check.items]]
label = "Column in orders that points at customers"
match = "regex"
expected = '''(?i)(the\s+)?[`"']?(orders\.)?customer[\s_-]?id[`"']?(\s+column)?'''
hint = "which column in orders holds a customer's primary key?"

[[check.items]]
label = "Column in order_items that points at orders"
match = "regex"
expected = '''(?i)(the\s+)?[`"']?(order_items\.)?order[\s_-]?id[`"']?(\s+column)?'''
hint = "which column in order_items holds an order's primary key?"

[[check.items]]
label = "Rows after joining orders to order_items"
match = "number"
expected = "6"
hint = "a join gives one row per match. Count from the order_items side."

[[check.items]]
label = "Sum of total after that join"
match = "regex"
expected = '''(?i)(aud\s*)?\$?\s*98(\.0+)?(\s*(dollars|aud))?|ninety[\s-]eight(\s+dollars)?'''
hint = "each order's total appears once for every line it joins to. Add up what the joined rows show."

[[check.items]]
label = "True total of the three orders"
match = "regex"
expected = '''(?i)(aud\s*)?\$?\s*44(\.0+)?(\s*(dollars|aud))?|forty[\s-]four(\s+dollars)?'''
hint = "add up total in orders itself, one row per order, with no join."

[[check.items]]
label = "Stretch: order counted most often"
match = "regex"
expected = '''(?i)(order\s+)?(no\.?\s*|number\s+)?#?\s*7001'''
optional = true
hint = "which order joins to the most lines?"
+++
# Project: describe the café's tables

## Concept

This is the chapter's project. There's no new idea in it. You'll describe three of the café's tables the way a data steward would: what one row means, which column is the key, how the tables point at each other, and which number a join gets wrong.

## Example

A bike-hire scheme's `trips` table, with a sample row:

| trip_id | rider_id | station | minutes |
|---|---|---|---|
| T1 | R4 | S1 | 12 |

Three of its boxes filled in:

| Box | Answer |
|---|---|
| Grain of trips: one row per… | trip |
| Primary key of trips | trip_id |
| Column in trips that points at riders | rider_id |

## Try it

A sample from the café's three tables:

`customers`:

| customer_id | name | suburb | email |
|---|---|---|---|
| 1 | Mia Thompson | Newtown | mia.t@example.com |
| 3 | Sam Lee | Marrickville | sam.lee@example.com |
| 10 | Sam Lee | Glebe | samlee88@example.net |
| 11 | Chloe Martin | Newtown | |

`orders`:

| order_id | customer_id | total |
|---|---|---|
| 7001 | 3 | 20.00 |
| 7002 | 10 | 10.00 |
| 7003 | 3 | 14.00 |

`order_items`:

| order_id | line_no | item | quantity |
|---|---|---|---|
| 7001 | 1 | Flat white | 2 |
| 7001 | 2 | Piccolo | 1 |
| 7001 | 3 | Lemon lime bitters | 1 |
| 7002 | 1 | Flat white | 2 |
| 7003 | 1 | Chai latte | 1 |
| 7003 | 2 | Ham and cheese croissant | 1 |

Fill in the boxes, using these tables.

- **Grain of orders** and **of order_items: one row per…**: answer each with one of *customer*, *order* or *order line*.
- **Primary keys:** type the column name. One table needs two columns together.
- **Columns that point at another table:** type the column name.
- **Rows after joining orders to order_items:** a whole number.
- **Sum of total after that join**, and the **true total** of the three orders: dollar amounts.

**Stretch goal:** which order's total is counted the most times after the join? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Do the join on paper: write each `order_items` row out with its order's `total` next to it.

## Check

Nine required boxes and one stretch, each matched on its own, ignoring capitals:

- orders: order (or "one row per order", "per order", "an order");
- order_items: order line (also line, order_line, order-line, product line, item line, line item, "per order line", "a line on an order"); item, product and order fail;
- `customer_id` (also customer id, id);
- `order_id` and `line_no` together, in either order, with `,`, `+`, `&`, `and` or `with` between, optionally "both …" (also line number); either one alone fails;
- `customer_id`; `order_id`;
- the number 6;
- 98 (also $98, 98.00, 98 dollars, ninety-eight), the fanned-out sum: 20 × 3 + 10 + 14 × 2;
- 44 (also $44, 44.00), the true total: 20 + 10 + 14;
- stretch: 7001 (also "order 7001").

It draws on: What a table is; Grain: what one row means; Primary keys; Foreign keys; What a join gives back; and Fan-out: when a join repeats rows.
