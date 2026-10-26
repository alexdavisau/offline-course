+++
id = "lineage"
question = "You can see where the number comes from. What next?"
reveals = ["pipeline", "payroll"]

[[choices]]
text = "Check the pipeline change log"
to = "change-log"

[[choices]]
text = "Open the business glossary entry for revenue"
to = "glossary"

[[choices]]
text = "Message the CEO now: the dashboard is wrong, and you've found where"
to = "told-ceo"
cost = "The CEO now wants an answer you didn't have yet"
+++
The lineage view draws rev_daily_v2 as a box in the middle of the page.

Upstream, the **orders_to_revenue** pipeline builds it from two sources: the orders system and the refunds and credits ledger. Downstream, two things read it: the CEO's dashboard, and payroll's monthly sales commission run.

So the gap starts somewhere in that pipeline, and the table matters to more people than the CEO.
