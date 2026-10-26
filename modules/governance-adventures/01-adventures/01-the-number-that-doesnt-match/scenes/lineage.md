+++
id = "lineage"
question = "You can see where the number comes from. What next?"
reveals = ["pipeline", "payroll"]

[[choices]]
text = "Check the pipeline change log"
to = "change-log"
needs = ["pipeline"]

[[choices]]
text = "Open the business glossary entry for revenue"
to = "glossary"
+++
The lineage view draws rev_daily_v2 as a box in the middle of the page.

Upstream, the **orders_to_revenue** pipeline builds it from two sources: the orders system and the refunds ledger. Downstream, two things read it: the CEO's dashboard, and payroll's monthly sales commission run.

So the gap starts somewhere in that pipeline, and the table matters to more people than the CEO.
