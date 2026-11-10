+++
key = "identity-proofing"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """An email from an address at the audit firm's domain asks Tom to set up an account for "our auditor, Dana Reyes". Tom gives the account the auditor role, and posts a security key to the address in the email. Dana signs in with it every day.

Two weeks later the audit firm says it has never heard of Dana Reyes. Which step failed?"""
hint = "the key, the role and the sign-ins all worked as designed. What was never checked, and when?"

[[check.items.options]]
text = "authentication: the security key let a stranger sign in day after day"
why = "The key did its job: it proved the person signing in held the key Larkspur sent. The mistake came before the key was ever posted."

[[check.items.options]]
text = "provisioning: the auditor role gave the account more than it needed"
why = "The role suited an auditor. The trouble is who received it."

[[check.items.options]]
text = "identity proofing: the request wasn't confirmed with the firm itself"
correct = true
why = "An email from a look-alike address isn't evidence. A call to the firm on a number Larkspur already held, or its confirmed list of staff, would have shown there was no Dana Reyes."

[[check.items.options]]
text = "federation: the audit firm's own sign-in should have been trusted"
why = "Federation trusts a partner's sign-in for its own staff. Here nobody at the firm had vouched for anyone."

[[check.items]]
label = "Item 2"
question = """Tom is on the help desk tonight. A caller says he's Kenji, on leave overseas with a new handset, and needs his MFA reset tonight to approve a payment run. He knows Kenji's staff number and office, and he's in a hurry.

What should Tom do before he resets anything?"""
hint = "anything the caller can say could have been looked up. What can't a stranger on the phone control?"

[[check.items.options]]
text = "call Kenji back on the number HR holds; reset only if he confirms"
correct = true
why = "A call back on a number Larkspur already holds checks the person against a trusted record. Recovery is proofing again, so it needs evidence the caller can't supply himself."

[[check.items.options]]
text = "ask for Kenji's date of birth and start date too, then reset at once"
why = "Personal facts like these are often on social media or in old emails. More of them is still something a stranger can know."

[[check.items.options]]
text = "reset it, then email Kenji's work address so he can report misuse"
why = "The email arrives after an impostor already has the account, and Kenji may not read it until he's back."

[[check.items.options]]
text = "reset it and send the new code by text to the number he's calling on"
why = "That number belongs to whoever is calling, so the code goes straight to them."

[[check.items]]
label = "Item 3"
question = """Four accounts are requested this week. Larkspur's most thorough identity proofing, a document check in person against a trusted record, takes a day to arrange, so Rosa keeps it for the request where a false identity would do the most harm.

Which request is that?"""
hint = "which account could do the most if the person isn't who they say?"

[[check.items.options]]
text = "a customer who wants a login to track their own parcels"
why = "A false identity here could see one person's deliveries at most."

[[check.items.options]]
text = "a new HR officer who'll read every staff record from day one"
why = "Every staff record is serious personal data, but this is read access. Admin on the booking servers can read, change or delete everything they hold, customers' records included, and hide what it did."

[[check.items.options]]
text = "a visiting driver who needs the guest Wi-Fi code for an afternoon"
why = "Guest Wi-Fi reaches the internet and nothing inside Larkspur."

[[check.items.options]]
text = "a contractor who'll hold admin on the booking servers for a month"
correct = true
why = "Admin on the booking servers can change or leak everything they hold, so an impostor there does the most harm: that account gets the strongest proofing."
+++
# Identity proofing

## Concept

**Identity proofing** checks that a real person is who they claim to be, before an account is made for them. It comes before **provisioning** (giving the account its access) and long before **authentication** (proving at each sign-in that you hold the account's factors).

Proofing compares evidence with a source you already trust:

- documents seen in person or on a video call, such as a passport or a driver licence;
- a record held by someone trusted: HR's signed contract, a partner's list of its staff;
- a call back on a number you already hold, never one the requester gives.

Match the evidence to the risk: more for an admin than for a guest. **Recovery is proofing again.** A help desk that resets someone's MFA must re-check who is asking, or the reset becomes the easiest way in.

## Example

A temp agency emails a dental practice: a receptionist will start on Monday and needs a login. The practice manager doesn't reply to the email. She phones the agency on the number in the practice's contract, confirms the temp's name, and on Monday morning checks the temp's driver licence before turning the login on.

That check happened once, before anything else. From then on, every sign-in is authentication.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | An auditor's account made from an email |
| 2 | A caller asking for an MFA reset |
| 3 | Where the strongest proofing belongs |

Item 1: identity proofing failed, because the request was never confirmed with the firm. Authentication is the tempting trap: the security key worked perfectly, for an impostor. The role was right for an auditor, and federation needs a partner who vouches for its staff.

Item 2: call back on the number HR holds. More personal facts is the tempting trap, since a stranger can look them up; emailing afterwards is too late, and texting the caller's own number hands them the code.

Item 3: the contractor with admin on the booking servers. The new HR officer is the tempting trap: every staff record is serious, but read access does less than admin, which can change, delete and hide as well as read. A customer's login and the guest Wi-Fi code reach very little.
