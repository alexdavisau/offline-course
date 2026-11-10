+++
id = "start"
question = "What do you do first?"

[[choices]]
text = "Ask Tom to cut the depot's server VLAN off at the switch, with the servers left running"
to = "isolate"

[[choices]]
text = "Tell Lena to switch every server in the depot off at the wall, now"
to = "powered-off"
cost = "Everything in the servers' memory, including how the attackers got in"

[[choices]]
text = "Have Sam wipe the servers and rebuild them from the gold image, so the depot opens on time"
to = "wipe-now"
+++
Lena has sent Ben a photo of a packing-office screen:

```
YOUR FILES ARE ENCRYPTED.
Do not switch off. Do not
contact police. Wait for
our price.
```

Ben is calm, but he looks after scanners, not servers. Tom Ellery, Larkspur's IT and security lead, and Sam Whitlock, the platform engineer, are both on the call within ten minutes.
