+++
key = "technical-implications"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "A change adds a new payroll export server. Larkspur's firewall uses an **allow list**. Which extra step must be in the change?"
hint = "with an allow list, what happens to anything that isn't on it?"

[[check.items.options]]
text = "nothing: new servers are allowed by default"
why = "That's how a deny list works. An allow list blocks everything it doesn't name."

[[check.items.options]]
text = "turn the allow list off during the change"

[[check.items.options]]
text = "add the new server to the allow list"
correct = true
why = "An allow list blocks whatever it doesn't name, so the new server stays blocked until the change adds it."

[[check.items.options]]
text = "restart every laptop"
+++
# Technical implications of a change

## Concept

A change touches more than the thing being changed. Before approval, check:

- **Allow lists and deny lists.** An **allow list** permits only what it names and blocks the rest; a **deny list** blocks what it names and permits the rest. A new system may need adding to one, or it won't work, or won't be protected.
- **Restricted activities**: what nobody may do during the change (such as editing the same system).
- **Downtime**: how long users lose the service, and whether that fits the window.
- **Restarts**: a **service restart** restarts a background service (a web server, say), interrupting everything that uses it; an **application restart** restarts only the one program, which affects fewer people.
- **Legacy applications**: old software that can't take the change, which may need to stay behind or be isolated.

## Example

A school adds a new printer. Its firewall uses a **deny list**: it blocks only the addresses it names.

The new printer isn't on that list, so it's permitted already: the firewall needs **no change**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Adding the server to the allow list is the only right pick. "Nothing" is the tempting wrong one (that's a deny list, the Example's case). Turning the allow list off and restarting laptops fail.
