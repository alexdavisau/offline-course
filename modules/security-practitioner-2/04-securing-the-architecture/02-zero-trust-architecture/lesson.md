+++
key = "zero-trust-architecture"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A contractor's account at Larkspur ended at 09:00. At 10:02 the booking app's gateway let the contractor's laptop open a session.

Sam reads the logs. The policy engine judged the request at 10:02 and decided "deny". At 10:02 the policy administrator sent that decision to the gateway. The gateway didn't act on it: it let the session through on a decision it had kept from the morning.

Which part of the architecture failed?"""
hint = "the decision was right, and it was sent. Where should it have taken effect?"

[[check.items.options]]
text = "the policy enforcement point, the data plane's gateway"
correct = true
why = "The gateway in front of the app is the enforcement point. It was told \"deny\" and let the session through anyway."

[[check.items.options]]
text = "the policy engine, which makes the control plane's decision"
why = "The engine decided \"deny\", which was right."

[[check.items.options]]
text = "the policy administrator, which passes on the engine's decision"
why = "It sent the decision at 10:02, as it should. Acting on it was someone else's job."

[[check.items.options]]
text = "user authentication: the ended account still signed in"
why = "The account was off, and the engine saw that: it decided \"deny\"."

[[check.items]]
label = "Item 2"
question = """Kenji opens the booking app from his Larkspur laptop, which is listed in Sam's device inventory. His password is right and he approves the multi-factor prompt on his phone.

The endpoint tool reports that the laptop's disk encryption has been off since it came back from repair on Monday.

What should the policy engine decide?"""
hint = "the engine weighs every signal, not just the strongest one. Which signal here is failing?"

[[check.items.options]]
text = "allow: a strong sign-in, on a laptop that's on the inventory"
why = "Both of those signals pass, but the device's health fails, and zero trust weighs every signal on each request."

[[check.items.options]]
text = "allow: he's in the office, behind Larkspur's firewall"
why = "Being on the office network earns nothing under zero trust."

[[check.items.options]]
text = "limit or refuse him until the disk is encrypted again"
correct = true
why = "The device is Larkspur's, but it isn't healthy: access is limited or refused until it is."

[[check.items.options]]
text = "lock his account until someone from IT has spoken to him"
why = "Kenji's identity checked out. What's failing is the laptop, and the access decision is about this request, not his account."
+++
# Zero trust architecture

## Concept

Security basics showed zero trust's rule: check every request. Here's how it's usually built, in two planes:

- The **control plane** decides. Its **policy engine** weighs each request against the policy and the signals it gets, and its **policy administrator** passes the decision on, opening or closing the session.
- The **data plane** carries the traffic. Its **policy enforcement point**, such as a gateway in front of an app, allows or blocks as it's told; it doesn't decide by itself.

The signals the objectives name:

- **user authentication**: who it is, and how strongly they proved it;
- **device management**: the device's **health** (encryption on, patched, endpoint tool running) and **inventory** (is it a device we know and manage?);
- **application access control**: this person may use this app, not the whole network.

Every signal counts on every request. One failing signal is enough to limit or refuse access.

## Example

At a dental practice, a receptionist opens the booking system on her own tablet at home. Her password and multi-factor sign-in are both right, and the tablet is fully updated.

But the tablet isn't on the practice's device inventory, so the policy engine **refuses** the request: a strong sign-in doesn't make an unknown device one of the practice's.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Which part of the architecture failed: the planes and their parts |
| 2 | Deciding on a request whose device health fails |

Item 1: the policy enforcement point, in the data plane, is the only right pick: the engine decided "deny" and the administrator passed it on, but the gateway acted on an old decision. The engine and the administrator are the tempting traps (each did its job); user authentication fails because the engine saw the account was off. Item 2: limit or refuse access until the disk is encrypted is the only right pick: the device is on the inventory but not healthy. A strong sign-in and a known laptop are the tempting trap (one failing signal is enough); the office network earns nothing; and Kenji's account isn't the problem.
