+++
key = "hallucination-bias-explainability"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Ana's coding assistant suggests `pip install parcel-route-helperkit` for a routing script. When it was suggested, no package of that name existed, and no real package has a name close to it.

A week later someone published one under that name, with code that sends environment variables to an outside server. Developers at two other companies had been given the same suggestion.

What started this chain?"""
hint = "which came first: the suggestion or the package?"

[[check.items.options]]
text = "poisoning: the attacker added the name to the assistant's data"
why = "The name was suggested before the package existed, and to strangers too: the attacker followed the assistant, not the other way round."

[[check.items.options]]
text = "a hallucination the attacker then registered"
correct = true
why = "The assistant invented a plausible name; the attacker published a package under it and waited for installs."

[[check.items.options]]
text = "model manipulation of Ana's copy of the assistant"

[[check.items.options]]
text = "a misspelling of a real package's name"
why = "That's typosquatting, which needs a real package to imitate. No real package has a name close to this one."

[[check.items]]
label = "Item 2"
question = """Larkspur trialled a routing model on Hollin Pharma's medicine runs. A Hollin auditor asks Rosa why the model moved the Ballarat depot's runs to the afternoon for the whole of October.

The vendor's reply is: "The model weighed many factors." Nobody at Larkspur can tell the auditor more.

What has the auditor found?"""
hint = "before anyone can judge whether the change was fair, what do they need?"

[[check.items.options]]
text = "the model is biased against regional depots"
why = "It may turn out to be bias, but nobody can tell yet: what the auditor has found is that no one can give a reason to check."

[[check.items.options]]
text = "the model hallucinated the routes"
why = "The routes are real runs, planned and driven; nothing in them was invented."

[[check.items.options]]
text = "the model's decision can't be explained"
correct = true
why = "Nobody can say why it decided as it did, so nobody can check it for bias, answer the auditor or appeal it: explainability is missing."

[[check.items.options]]
text = "the depots' data was used without consent"
+++
# Hallucination, bias and explainability

## Concept

- **Hallucination**: confident output that's wrong or invented. For security, the dangerous kind is a made-up **package** name in a coding assistant's answer. Attackers note names assistants invent, publish a harmful package under one, and wait for someone to install it (**slopsquatting**, a supply-chain risk). Before installing, check that the package exists, who publishes it and how long it has.
- **Bias**: unfair results for some groups, usually learnt from skewed or historic data.
- **Explainability**: being able to say why a model reached a decision. Without it, nobody can check a decision for bias, answer an auditor or let a person appeal.
- **Ethical considerations**: whether AI should make the decision at all, who is accountable for it, and whether people know and agreed.

## Example

A local council's model ranks repair requests, trained on past years' records. Requests from one suburb, which a smaller office used to log by hand, days late, keep landing at the bottom.

Nobody tampered with the records; the model learnt their history: **bias**.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Package hallucination (slopsquatting) against poisoning and typosquatting |
| 2 | Explainability against bias (an auditor's question nobody can answer), options phrased as findings |

Item 1: a hallucination is the only right pick; poisoning is the tempting trap (an attacker is involved, but the name was suggested before the package existed, to strangers too); typosquatting needs a real package to imitate, and none is close. Item 2: explainability is the only right pick; bias is the tempting trap (it might be bias, but nobody can tell until someone can say why the model decided); hallucination and privacy don't fit the question asked.
