+++
id = "start"
question = "What do you do first?"

[[choices]]
text = "Read Sam's change request properly"
to = "request"

[[choices]]
text = "Ask Hugo whether the board could approve it by email this afternoon"
to = "hugo"
cost = "Twenty minutes, and Hugo wondering why a Friday change needs rushing"

[[choices]]
text = "Tell Sam to go ahead: it's a security improvement, and he knows the API better than anyone"
to = "push-now"
+++
Sam's message ends: "It's one setting. Ten minutes' work, and TLS 1.0 is gone before Monday."

He's right that TLS 1.0 should go. He's also attached a change request, which nobody else has read yet.
