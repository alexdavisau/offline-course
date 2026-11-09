+++
key = "policies-to-know"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A driver used a Larkspur tablet, issued with his truck, to stream films through the night on a long-haul trip, and the depot's mobile data ran out by Wednesday. Tom wants a rule that would have covered it.

Which policy sets that rule?"""
hint = "whose tablet was it? Then ask what the rule is about: the device, or what he did with it."

[[check.items.options]]
text = "BYOD, since it's a mobile device"
why = "BYOD sets the conditions for doing work on a personal device. This tablet is Larkspur's."

[[check.items.options]]
text = "the acceptable use policy (AUP)"
correct = true
why = "What anyone may and may not do with Larkspur's systems, wherever they are: the AUP."

[[check.items.options]]
text = "access control, for who uses tablets"
why = "He was meant to use the tablet. The rule he needed is about what he used it for."

[[check.items.options]]
text = "the information security policy"
why = "It sets leadership's intent for security as a whole. Rules for conduct on Larkspur's systems sit in the AUP beneath it."

[[check.items]]
label = "Item 2"
question = """Larkspur keeps customers' delivery records for seven years. Sam finds records from 2017 on the archive server, deletes them in the file manager and empties its bin. A week later, a recovery tool brings every file back.

Which policy did the deletion fall short of?"""
hint = "the records were due to go, and Sam was right to remove them. What went wrong is how."

[[check.items.options]]
text = "classification and retention of data"
why = "Retention said the records were due to go, and Sam acted on it. How data is destroyed is the disposal policy's job."

[[check.items.options]]
text = "privacy, as the records name people"
why = "Privacy covers how personal information is collected, used and shared. Destroying it beyond recovery is disposal."

[[check.items.options]]
text = "the incident response policy"
why = "Nothing has been stolen or misused. Deleting badly is a gap in how data is destroyed."

[[check.items.options]]
text = "the policy for disposal of data"
correct = true
why = "Deleting a file leaves it recoverable. The data disposal policy says how data and media are destroyed so nothing comes back."

[[check.items]]
label = "Item 3"
question = """A stranger emails Ana: she has found that changing one number in a tracking link shows another customer's parcel and address. She'll send the details, but asks first whether Larkspur will take action against her. Nothing suggests anyone has misused it.

Which policy should answer her?"""
hint = "she's outside Larkspur, and she's asking what happens to someone who reports a flaw."

[[check.items.options]]
text = "the vulnerability disclosure policy"
correct = true
why = "How outsiders report a flaw, what's in scope, and that Larkspur won't act against someone working in good faith: the vulnerability disclosure policy, which Reporting and disclosure called a responsible disclosure policy."

[[check.items.options]]
text = "incident response, as customers are exposed"
why = "Larkspur will fix the flaw, but nothing suggests misuse yet, and the IR policy guides Larkspur's own response. It promises an outsider nothing."

[[check.items.options]]
text = "privacy, since addresses can be seen"
why = "The privacy policy says how Larkspur handles personal information. It doesn't tell a finder how to report, or what will happen to her."

[[check.items.options]]
text = "the acceptable use policy for the site"
why = "An AUP binds the people using Larkspur's systems. It doesn't tell a finder how to report, or promise her anything."
+++
# Ten policies to know

## Concept

Security basics' **Policies, standards, procedures and guidelines** said what a policy is. The exam names ten:

- **Information security policy**: leadership's intent; the others support it.
- **Acceptable use policy** (**AUP**): what anyone may and may not do with the organisation's systems.
- **BYOD** (bring your own device): the conditions for working on a personal device.
- **Clean desk**: nothing sensitive left out; screens locked.
- **Access control**: how access is granted, reviewed and removed.
- **Data classification and retention**: each kind of data's label, and how long it's kept.
- **Data disposal**: how data and media are destroyed beyond recovery.
- **Incident response**: who leads, and what's reported, by when.
- **Vulnerability disclosure**: how outsiders report a flaw safely (**Reporting and disclosure**).
- **Privacy**: how personal information is collected, used and shared.

Ask what a rule is about: conduct, a device, data's life, or outsiders.

## Example

A sports club's handbook says committee members lock their laptop screens before leaving the clubhouse, and never leave the printed members' list on the bar.

Both rules are about what's left lying around for others to see: a **clean desk** policy.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Misusing a work tablet |
| 2 | Records deleted but recoverable |
| 3 | An outsider reporting a flaw |

Item 1: the AUP is the only right pick. BYOD is the tempting trap, but it covers personal devices, and the tablet is Larkspur's. Access control is about who may use it, and the information security policy sits above the specific rules.

Item 2: data disposal is the only right pick. Retention is the tempting trap: it said the records were due to go, but not how. Privacy covers how personal information is used, and nothing has been misused for an incident.

Item 3: the vulnerability disclosure policy is the only right pick. Incident response is the tempting trap, but it guides Larkspur's own response and promises the finder nothing. Privacy and the AUP don't tell an outsider how to report.
