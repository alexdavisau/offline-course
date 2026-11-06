+++
id = "staging"
question = "The test scanner failed. What do you do?"
reveals = ["staging-fail"]

[[choices]]
text = "Ask Ben Tasker, who looks after the scanners, why it fails"
to = "ask-ben"

[[choices]]
text = "Go ahead tonight anyway: the test scanner is an old unit, and Sam can patch forward if the real ones complain"
to = "fail-forward-blind"
+++
Sam makes the change in staging, the test copy of Larkspur's systems. The tracking site connects. The customer app connects.

The test scanner on Sam's desk shows one line: `handshake failed`.
