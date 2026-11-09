+++
id = "restore"
question = "Brisbane is back. What about the delivery list?"
reveals = ["ndb"]

[[choices]]
text = "Ask Rosa to assess the copy under the Notifiable Data Breaches scheme, today"
to = "notify"

[[choices]]
text = "Say nothing: the servers are back, nobody has complained, and nothing was paid"
to = "say-nothing"
+++
Tom updates `vpn-bne` to 9.4 and resets every account on it. Sam rebuilds the four servers from the gold image, restores the data from the 01:00 backups, and watches their connections all Sunday.

On Sunday evening Tom checks the flow records for the night: at 02:52, while the servers were being encrypted, `sync-bne` sent 61 MB to `203.0.113.230`. The only file that size is the delivery list: customers' names, addresses and phone numbers.
