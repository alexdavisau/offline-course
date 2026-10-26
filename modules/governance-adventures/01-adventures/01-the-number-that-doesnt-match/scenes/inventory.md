+++
id = "inventory"
question = "Two tables, two answers. What next?"
reveals = ["endorsed", "unendorsed"]

[[choices]]
text = "Open the business glossary entry for revenue"
to = "glossary"

[[choices]]
text = "Open the lineage view for rev_daily_v2"
to = "lineage"

[[choices]]
text = "Point the dashboard at the endorsed table and drop rev_daily_v2: it's an unendorsed copy"
to = "deleted-payroll"
+++
A search for "revenue" in the data inventory finds two tables.

**finance.revenue_monthly** is marked endorsed. Its description reads "Month-end revenue, reconciled by Finance". Its September figure is $4.46m.

**sales.rev_daily_v2** isn't endorsed and has no description. Its September total is $4.82m, and the inventory shows that it is the table the CEO's dashboard reads.
