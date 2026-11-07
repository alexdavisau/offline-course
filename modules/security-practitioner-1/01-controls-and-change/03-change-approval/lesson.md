+++
key = "change-approval"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Sam wants to move the booking system's database to a bigger server next month. Nobody at Larkspur has done a move like it before, and booking will be down for an hour on a Sunday night. Nothing is broken. Who approves it?"
hint = "the expert who asks for a change isn't the one who approves it."

[[check.items.options]]
text = "Sam, as the expert"
why = "Approval comes from someone other than the person asking, so a second set of eyes sees the plan."

[[check.items.options]]
text = "nobody: it's routine"

[[check.items.options]]
text = "Hugo alone, as IT service manager"
why = "One manager doesn't approve a normal change on his own: the board reviews it, so the people it affects get a say."

[[check.items.options]]
text = "the change advisory board"
correct = true
why = "A one-off move, planned weeks ahead with nothing broken, isn't a standard change or an emergency: it's a normal change, and normal changes go to the change advisory board."
+++
# Who approves a change

## Concept

Security basics' **Baselines and change management** gave the steps: request, assess, approve, test, schedule, and a way back. Security+ adds who approves which kind of change:

- A **standard change** is low risk and done often the same way, so it's **pre-approved**: no meeting needed.
- A **normal change** is anything else that's planned. The **change advisory board** (**CAB**), a group from IT and the business, reviews and approves it.
- An **emergency change** fixes an outage or an attack now, approved quickly by a few named people and reviewed afterwards.

Every change has an **owner**, who answers for it, and **stakeholders**, the people it affects, who get a say before it's approved.

## Example

A council's IT desk resets forgotten passwords many times a day, the same way each time. It's on the council's list of standard changes.

So a reset is a **standard change**: pre-approved, no board review needed.

## Try it

**Hugo Brandt** is Larkspur's IT service manager. He chairs the change advisory board, which meets every Tuesday.

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The change advisory board is the only right pick: a move nobody has done before isn't a routine, pre-approved standard change, and nothing is broken, so it's a normal change. Sam, as the expert, is the tempting wrong one (requester approving their own change). Hugo alone fails (one manager, not the board, and the board is what reviews a normal change); nobody fails.
