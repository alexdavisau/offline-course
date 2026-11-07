+++
key = "technical-implications"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Sam's change for Saturday night turns off SMB version 1, an old and insecure way of sharing files, on Larkspur's file server. The depots' weighbridge terminals, which weigh each truck at the gate, save their weight records to that server, and they only speak SMB version 1: their maker closed down in 2020, so no update will come. What must the change plan for?"
hint = "after the change, what can the terminals still do, and can anything make them do more?"

[[check.items.options]]
text = "allow list: add the terminals to the firewall's allow list"
why = "The terminals already reach the file server. What they can't do is speak the only protocol the server will accept after the change."

[[check.items.options]]
text = "restart: restart the terminals after the change"
why = "A restart doesn't teach the terminals a newer protocol. They come back speaking SMB version 1, and the server still refuses it."

[[check.items.options]]
text = "legacy application: the terminals need their own plan"
correct = true
why = "Their software can't be updated, so the plan must handle them: isolate them with a path of their own, save their records another way, or replace them, before the change goes in."

[[check.items.options]]
text = "downtime: none, since turning a feature off is instant"
why = "Turning SMB version 1 off takes seconds, but every terminal that needs it stops saving its records from that moment."
+++
# Technical implications of a change

## Concept

A change touches more than the thing being changed. Before approval, check:

- **Allow lists and deny lists.** An **allow list** permits only what it names and blocks the rest; a **deny list** blocks what it names and permits the rest. A new system may need adding to one, or it won't work, or won't be protected.
- **Restricted activities**: only the approved work is done; anything outside the change's scope waits for its own approval.
- **Downtime**: how long users lose the service, and whether that fits the window.
- **Restarts**: a **service restart** restarts a background service (a web server, say) and everything it hosts; an **application restart** restarts only the one program whose settings changed.
- **Legacy applications**: old software that can't take the change, which may need to stay behind or be isolated.

## Example

A school adds a new printer. Its firewall uses a **deny list**: it blocks only the addresses it names.

The new printer isn't on that list, so it's permitted already: the firewall needs **no change**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The legacy application is the only right pick: the terminals' software can't speak anything newer and will never be updated, so the change must plan for them. The allow list is the tempting wrong one (the terminals already reach the server; the protocol is the problem). A restart fails (the terminals come back speaking the same old protocol), and so does "no downtime" (the terminals stop saving records the moment the change goes in).
