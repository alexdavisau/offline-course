+++
id = "ana"
question = "What next?"

[[choices]]
text = "Try the change in staging, with a test scanner connected"
to = "staging"

[[choices]]
text = "Ask Ben Tasker whether the scanners support TLS 1.2"
to = "ask-ben"
needs = ["dependency-map"]
+++
Ana Lima, the tracking app's lead developer, gets back to you after an hour. "The site and the app moved to TLS 1.2 last year. The scanners aren't ours, though. Ask Ben."
