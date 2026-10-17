+++
key = "table-vs-column"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?column([\s-]+level)?(\s+lineage)?'''
match = "regex"
hint = "you want to know which source columns one column was made from."
+++
# Table lineage and column lineage

## Concept

Lineage comes at two levels of detail.

- **Table lineage** shows which tables feed which: the big picture.
- **Column lineage** goes finer: which source columns a given column was made from.

Use table lineage to see what depends on what. Use column lineage when one figure looks wrong and you need its exact ingredients, or when you need to know where a sensitive column ended up. (In Alation, these are *table-level lineage* and *column-level lineage*.)

## Example

At a gym:

- table lineage says `visits` feeds `monthly_visits_report`;
- column lineage says the report's `avg_stay` is made from `visits.checkout_time` minus `visits.checkin_time`.

## Try it

The `net_sales` column in one of the café's reports looks wrong. You want to know exactly which source columns it was calculated from.

Do you need table lineage or column lineage? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be column (also accepted: column lineage, column-level lineage, column level). Table and table lineage fail.
