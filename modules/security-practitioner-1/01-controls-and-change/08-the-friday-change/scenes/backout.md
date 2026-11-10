+++
id = "backout"
question = "How do you put it to the board?"
reveals = ["backout-tested"]

[[choices]]
text = "Take it to the board: firmware first, then the TLS change in a maintenance window, with the tested backout"
to = "rescheduled"
needs = ["legacy-firmware", "backout-tested"]

[[choices]]
text = "Skip the firmware and the board: with a backout ready, it's safe to try tonight"
to = "tonight"
+++
Sam sets the API back to TLS 1.0 in staging. The test scanner reconnects within two minutes. He writes the steps into the request under "Backout".
