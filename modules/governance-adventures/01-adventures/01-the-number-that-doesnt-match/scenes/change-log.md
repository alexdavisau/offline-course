+++
id = "change-log"
question = "You know what changed. What do you do?"
reveals = ["change"]

[[choices]]
text = "Ask Priya to confirm the board figure and the cause"
to = "ask-priya"
needs = ["owner"]

[[choices]]
text = "Find out who owns revenue in the business glossary"
to = "glossary"

[[choices]]
text = "Revert the pipeline change yourself, so the dashboard matches Finance tonight"
to = "reverted"
+++
The pipeline change log for orders_to_revenue has one entry in the last two months. Three weeks ago, Jordan changed the refunds step "to speed up the nightly run". Since that change, the refunds step is skipped: nothing that comes back from a customer is subtracted any more.

The refunds ledger shows $0.33m of refunds for September. That's most of the $0.36m gap between the two figures.
