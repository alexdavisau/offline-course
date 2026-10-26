+++
id = "lineage"
question = "You can see where the numbers come from. What do you do?"
reveals = ["lineage", "dupes"]

[[choices]]
text = "Point the dashboard at orders_clean and tell Priya"
to = "fix"

[[choices]]
text = "Delete the refund rows from orders_v2 so the totals match"
to = "deleted"
+++
The dashboard reads orders_v2. That table counts refunds as extra sales, which explains the gap.
