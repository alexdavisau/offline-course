+++
key = "practice-round"
work_area = "answer"
revision = 2

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "A software fault in a hospital system changes some medication doses to ten times the prescribed amount. Which security property has failed MOST directly?"
hint = "the doses are wrong, not seen or missing."

[[check.items.options]]
text = "confidentiality"

[[check.items.options]]
text = "availability"

[[check.items.options]]
text = "integrity"
correct = true
why = "The doses were changed wrongly, so the information is no longer accurate: that's integrity."

[[check.items.options]]
text = "non-repudiation"

[[check.items]]
label = "Item 2"
question = "A company decides its new online chat feature carries too high a risk of leaking customer data, and withdraws the feature entirely. Which risk treatment is this?"
hint = "the feature is gone, so the risky activity has stopped."

[[check.items.options]]
text = "accept"

[[check.items.options]]
text = "transfer"

[[check.items.options]]
text = "reduce"

[[check.items.options]]
text = "avoid"
correct = true
why = "Withdrawing the feature stops the risky activity altogether, which is avoiding the risk."

[[check.items]]
label = "Item 3"
question = "The morning after a break-in, a locksmith replaces the smashed door lock. What purpose does the repair serve?"
hint = "it acts after the damage, to put things back."

[[check.items.options]]
text = "corrective"
correct = true
why = "Replacing the lock fixes things after the damage, which is what a corrective control does."

[[check.items.options]]
text = "detective"

[[check.items.options]]
text = "preventive"

[[check.items.options]]
text = "deterrent"

[[check.items]]
label = "Item 4"
question = "A caller says she's from the IT help desk and needs your password to fix a problem with your account. What is this?"
hint = "the attack comes through a phone call."

[[check.items.options]]
text = "baiting"

[[check.items.options]]
text = "vishing"
correct = true
why = "A fake phone call is vishing."

[[check.items.options]]
text = "tailgating"

[[check.items.options]]
text = "smishing"

[[check.items]]
label = "Item 5"
question = "A business says its ordering system must be running again within four hours of any failure. Which target is that?"
hint = "this is about how long the system may be down, not how much data is lost."

[[check.items.options]]
text = "RPO"

[[check.items.options]]
text = "residual risk"

[[check.items.options]]
text = "RTO"
correct = true
why = "The longest a system may be down is the recovery time objective, RTO."

[[check.items.options]]
text = "a key risk indicator"

[[check.items]]
label = "Item 6"
question = "A new payroll clerk is given access to the whole HR system \"in case she needs it\". Which principle does this break?"
hint = "she got far more than her job needs."

[[check.items.options]]
text = "separation of duties"

[[check.items.options]]
text = "defence in depth"

[[check.items.options]]
text = "non-repudiation"

[[check.items.options]]
text = "least privilege"
correct = true
why = "Least privilege gives each person only the access their job needs, and she was given far more."

[[check.items]]
label = "Item 7"
question = "Which of these sign-ins uses more than one kind of factor?"
hint = "count the kinds of factor: know, have, are."

[[check.items.options]]
text = "a bank card and its PIN"
correct = true
why = "A card is something you have and a PIN is something you know, so the two factors are different kinds."

[[check.items.options]]
text = "a password and a PIN"

[[check.items.options]]
text = "a password and a security question"

[[check.items.options]]
text = "two different fingerprints"

[[check.items]]
label = "Item 8"
question = "An organisation grants access based on the person's department, the time of day and whether the device is company-managed. Which access control model is this?"
hint = "the decision uses several attributes, not just a role."

[[check.items.options]]
text = "DAC"

[[check.items.options]]
text = "ABAC"
correct = true
why = "The rules look at attributes (department, time of day and device), which is attribute-based access control."

[[check.items.options]]
text = "RBAC"

[[check.items.options]]
text = "MAC"
+++
# Practice round

## Concept

Eight practice items in the exam's style, on the first three domains. They bring no new idea: each one tests a lesson you've already done.

These are practice in the exam's style, written fresh for this course. They aren't real exam questions, and this isn't a mock exam: it isn't timed or drawn from a pool.

For each item, read the question's key word, strike out the answers that are clearly wrong, and pick the best of the rest.

## Example

An item, worked through:

A company's website is unreachable for a day because of a flood of fake traffic. Which property failed: (a) integrity, (b) confidentiality, (c) availability, (d) privacy?

Nothing was changed or seen, so integrity, confidentiality and privacy go. The site couldn't be used: **availability**, so you would pick c.

## Try it

Pick an answer for each item. Press **Check** as often as you like; each item ticks off on its own. Press **Reset** to clear your answers.

## Check

Practice in the exam's style, not a mock exam. Eight one-answer questions, each checked on its own; the correct option of each is marked in the front matter, with a line on why. The home lesson each item tests:

| Item | Home lesson |
|---|---|
| 1 | Integrity: information stays accurate |
| 2 | Four ways to treat a risk |
| 3 | Preventive, detective and corrective controls |
| 4 | Social engineering |
| 5 | How long down, how much lost |
| 6 | Least privilege |
| 7 | Multi-factor means different kinds |
| 8 | Access control models |

Items 1 to 3 are domain 1, items 4 and 5 domain 2, items 6 to 8 domain 3. Each letter is the correct option twice. No item repeats a Try it from either part.
