+++
id = "start"
question = "What do you do first?"

[[choices]]
text = "Ask in the team channel who owns the orders tables"
to = "channel"
cost = "Half a day waiting for replies"

[[choices]]
text = "Refresh the dashboard and compare again"
to = "refresh"

[[choices]]
text = "Message the owner of the orders tables directly"
to = "fix"
needs = ["owner"]
+++
The dashboard says revenue was 8% higher than Finance's report. Nobody on the team can say why.
