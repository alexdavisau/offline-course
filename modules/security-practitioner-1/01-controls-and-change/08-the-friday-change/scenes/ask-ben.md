+++
id = "ask-ben"
question = "What now?"
reveals = ["legacy-firmware"]

[[choices]]
text = "Ask Sam to test a backout in staging before anything is booked"
to = "backout"

[[choices]]
text = "Book the firmware update and the TLS change for the same night, to get it over with"
to = "same-night"
cost = "A week lost when the board sends it back"
+++
Ben Tasker knows the scanners well. "They're all on the same firmware, and it speaks TLS 1.0 and nothing newer. The vendor has an update that adds 1.2. Loading it onto 180 scanners across five depots takes me about a week, a few each shift as they sit in their chargers."
