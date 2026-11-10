+++
id = "backups"
question = "The backups are safe. What next?"
reveals = ["immutable-backups"]

[[choices]]
text = "Read vpn-bne's logs: the memory dump pointed at it"
to = "vpn"
needs = ["memory-first"]

[[choices]]
text = "Ask Tom how an attacker could have reached the depot's servers"
to = "tom"

[[choices]]
text = "Reply to the ransom message now and ask the price, to buy time"
to = "pay-quick"
+++
Sam checks the backup store. Last night's backups of all four Brisbane servers finished at 01:00. They're immutable: nobody, Larkspur's own admins included, can change or delete them before they expire. Last month's test restore of `sync-bne` worked.

"Whatever they've done to the servers," Sam says, "we can have the data back."

A second message arrives on every Brisbane screen: a price, 9 bitcoin, and an address to write to.
