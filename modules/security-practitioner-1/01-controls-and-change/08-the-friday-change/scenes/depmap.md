+++
id = "depmap"
question = "How do you find out whether they'll all cope with TLS 1.2?"
reveals = ["dependency-map"]

[[choices]]
text = "Try the change in staging, with a test scanner connected"
to = "staging"

[[choices]]
text = "Ask Ana Lima whether the tracking site and the app support TLS 1.2"
to = "ana"
cost = "An hour waiting on Ana, about the two systems that were never the risk"
+++
Larkspur's dependency map has a row for the tracking API. Three things call it:

| Caller | Built by |
|---|---|
| Tracking site | Ana's team |
| Customer app | Ana's team |
| Handheld scanners (180) | the vendor |

"Impact: none expected" was written without this table.
