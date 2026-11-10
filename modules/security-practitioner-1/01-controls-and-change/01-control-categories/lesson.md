+++
key = "control-categories"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Every evening the night-shift staff walk the depot, check that each dock door is shut and locked, and sign the sheet. Which **category** of control is that walk?"
hint = "is it a thing, a rule on paper, or something people do each day?"

[[check.items.options]]
text = "technical"
why = "No software or setting does the work here; people do."

[[check.items.options]]
text = "managerial (administrative)"

[[check.items.options]]
text = "operational"
correct = true
why = "People carry it out, day after day, as part of the job: that's an operational control."

[[check.items.options]]
text = "physical"
why = "The dock doors and their locks are physical controls, but the walk that checks them is something people do: operational."
+++
# Four categories of control

## Concept

This course builds on **Security basics, parts 1 and 2**; the Shell course's **Reading and redirecting** to **Text power tools**; the Regex course's **Matching characters** to **Regex in real tools**; the Python course's **Values** to **Functions**; and the SQL course's **Asking questions** to **Joins**. Their ideas aren't taught again.

Security basics sorted controls into three kinds; Security+ has four **categories**:

- **Technical** (or **logical**): software and settings (encryption, a firewall rule).
- **Managerial**: Security basics' "administrative": decisions and rules on paper (a policy, a risk assessment).
- **Operational**: carried out by people, day to day (guard patrols, running backups, delivering training).
- **Physical** (or **environmental**): things you can touch (a fence, a lock).

Ask what does the work: a computer, a written decision, people doing a routine, or something solid.

Security basics' CIA, AAA, non-repudiation, zero trust and least privilege appear in the objectives under **defence in depth**.

## Example

A sports club fits a heavy padlock to its equipment shed.

The lock itself keeps people out: something solid does the work, so it's a **physical** control.

## Try it

You're **Larkspur Freight**'s first security analyst, a year on from Security basics: five depots, 260 staff, and a new contract with Hollin Pharma. You report to Tom.

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Operational is the only right pick: people do the walk as a routine. Physical is the tempting wrong one (the doors and locks are physical, the walk isn't). Technical and managerial fail.
