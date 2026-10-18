+++
key = "what-is-a-data-product"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(option\s+)?\(?b\)?(\s*[-–:,.)]?\s*(the\s+)?["“]?caf[eé]\s+sales["”]?)?|(the\s+)?["“]?caf[eé]\s+sales["”]?'''
match = "regex"
hint = "look for a purpose, a named owner and a promise."
+++
# What a data product is

## Concept

A **data product** is data packaged for a purpose. It bundles:

- a curated set of tables and metrics, chosen for that purpose;
- a plain description of what it's for;
- a **named owner** to ask;
- **promises** about it, such as how fresh it is.

A table on its own is just a thing that exists. A data product is something you can rely on, because you know what it's for, who stands behind it, and what it promises. (Alation uses the same name, *data product*.)

## Example

A gym's "**Member engagement**" product bundles the `members` and `visits` tables with the visits-per-week metric. It says in plain words what it's for, it's owned by the fitness manager, and it promises a refresh every morning.

A copy of `visits` saved to someone's laptop has the same rows, but no purpose, no owner and no promise. It's a table, not a product.

## Try it

Which of these is a data product?

- **(a)** a raw copy of the café's whole `orders` table, with no description;
- **(b)** "**Café Sales**": the `orders` and `order_items` tables plus the weekly sales metric, described in plain words, owned by Ana Costa, the café manager, and refreshed by 7:00 each day;
- **(c)** a spreadsheet of sales emailed once, last year.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), option b, Café Sales, "b) Café Sales", "B - Café Sales"). a and c fail.
