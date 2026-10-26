+++
id = "glossary"
question = "You know what revenue means here. What next?"
reveals = ["net", "owner"]

[[choices]]
text = "Open the lineage view for rev_daily_v2"
to = "lineage"

[[choices]]
text = "Check the pipeline change log"
to = "change-log"
needs = ["pipeline"]

[[choices]]
text = "Put both in the pack: gross $4.82m for Sales, net $4.46m for Finance"
to = "both-figures"

[[choices]]
text = "Edit the glossary entry to say gross, so it matches the CEO's dashboard"
to = "glossary-changed"
+++
The business glossary entry for **Revenue** is short:

> Net revenue: sales less refunds and credits, recognised in the month. Gross sales is a separate term.

It is marked as approved, and its owner is Priya Raman in Finance. She also owns finance.revenue_monthly.

A dashboard that counts refunds as sales would come out higher than Finance's figure, by about the size of a month's refunds.
