+++
key = "threat-actors-in-depth"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Carrow Logistics, a rival freight firm, wants Larkspur's customer price list so it can undercut every quote. It pays a freelance hacker to break into the booking system from the internet and copy the list.

Tom is adding this threat to the risk register. Which threat actor should he name as its source?"""
hint = "who wants the price list, and who is only being paid to fetch it?"

[[check.items.options]]
text = "a crime syndicate, since money was paid for a crime"
why = "Money changed hands, but the hacker is only the means. A syndicate attacks for its own profit; here a rival business wants the list and directs the attack."

[[check.items.options]]
text = "an insider, since the list was on Larkspur's own system"

[[check.items.options]]
text = "an unskilled attacker, since one freelancer worked alone"

[[check.items.options]]
text = "a competitor, since it directs the attack"
correct = true
why = "A rival business wants the list for a commercial advantage and paid for the attack: the competitor is the actor, and the hired hacker is the means."
+++
# Threat actors in depth

## Concept

Security basics named five threat actors. Security+ has its own names for them:

| Security basics | Security+ |
|---|---|
| opportunist | **unskilled attacker** |
| cybercriminals | **crime syndicate** (organised crime) |
| nation-state | **state-sponsored** |
| hacktivist | **hacktivist** |
| insider | **insider** |

It adds three more:

- **accidental** or **unintentional**: an insider whose mistake does the harm, with no plan behind it;
- **competitor**: a rival business after an advantage;
- **terrorist**: aims to cause harm or fear for a cause.

Describe any actor by its **attributes**: **internal** or **external** (does it have inside access?), **resources and funding**, and **sophistication** (ready-made tools, or its own).

Name the actor who is behind an attack and wants its result. Someone paid to carry it out is the means, not the actor.

## Example

A bakery's new apprentice emails the full customer list, phone numbers and all, to a flour supplier instead of the owner. Nobody meant any harm.

That's an **accidental** insider: internal, needing no resources and no sophistication at all.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The competitor is the only right pick: Carrow wants the list and paid for the attack. The crime syndicate is the tempting trap (money was paid for a crime, but the hired hacker is the means, not the actor). Insider fails: the attack came from outside, whatever system held the list. Unskilled attacker fails: working alone says nothing about skill, and someone was hired for theirs.
