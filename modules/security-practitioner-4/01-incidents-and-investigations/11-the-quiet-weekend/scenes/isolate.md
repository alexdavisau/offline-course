+++
id = "isolate"
question = "The depot's servers are cut off and still running. What next?"
reveals = ["isolated"]

[[choices]]
text = "Ask Sam to capture sync-bne's memory before anything else"
to = "memory"

[[choices]]
text = "Check that last night's backups are safe"
to = "backups"
cost = "An hour in which a reboot or a crash could have lost the servers' memory"
+++
Tom closes the depot's server VLAN at its core switch from head office. The four Brisbane servers, `sync-bne`, `fw-bne`, `prn-bne-2` and `coldmon-bne`, keep running, but they can reach nothing and nothing can reach them, except Sam's forensic workstation.

"Contained," Tom says. "Not cleaned. Whatever's on them is still on them."
