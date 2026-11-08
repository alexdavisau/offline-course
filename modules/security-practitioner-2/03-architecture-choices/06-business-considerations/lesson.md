+++
key = "business-considerations"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Sam proposes moving the nightly backups of Larkspur's staff records to the cloud provider's region in another country. It's 30% cheaper, and Larkspur has no rule about where those records are kept.

Rosa objects: there, a local judge could order the provider to hand the backups over, and Larkspur might never be told.

Which consideration is Rosa raising?"""
hint = "would her worry change if the same records stayed in Australia? Think about whose courts could act."

[[check.items.options]]
text = "data sovereignty: abroad, another country's laws apply"
correct = true
why = "Where data is stored decides whose laws can reach it. Abroad, that country's courts can demand it from the provider."

[[check.items.options]]
text = "data residency: the backups would sit outside Australia"
why = "True, but residency matters when a rule says where data must sit, and Larkspur has none for these records. Rosa's worry is whose laws reach them there."

[[check.items.options]]
text = "data classification: staff records are sensitive"
why = "They are, but the label is the same in any country. Rosa's point changes with where they're stored."

[[check.items.options]]
text = "ownership: Larkspur, not the provider, owns the records"
why = "Larkspur owns them wherever they're stored. What changes abroad is which courts can reach them."

[[check.items]]
label = "Item 2"
question = """To save money, Sam suggests moving the delivery manifests into the shared storage area that holds Larkspur's marketing images. It's in the same Australian region, and one rule covers it: every staff account can read everything there.

Some manifests list deliveries of Hollin's prescription medicines to named patients' homes. Rosa says no.

Which consideration decides it?"""
hint = "Sam's reason is the money. What is Rosa's reason about?"

[[check.items.options]]
text = "cost: the shared area is cheaper but slower"
why = "Cost is why Sam suggested it, not why Rosa refuses."

[[check.items.options]]
text = "data sovereignty: the shared area's laws differ"
why = "It's in the same Australian region, so the same laws apply."

[[check.items.options]]
text = "data classification: the manifests need more care"
correct = true
why = "Named patients' medicines are sensitive health information. Their classification rules out a store every staff account can read."

[[check.items.options]]
text = "ownership: the marketing team runs that storage area"
why = "Who runs the area matters less than who can read it: every staff account could see named patients' medicines."
+++
# Business considerations

## Concept

**Business considerations** weigh where and how data and systems may live:

- **Data sovereignty**: data is subject to the laws of the country it's stored in. Store it abroad, and that country's courts and agencies may be able to demand it from your provider. **Data residency** is where the data physically sits; a residency rule ("keep it in Australia") is how a contract or law acts on sovereignty. Objective 3.1 names sovereignty; residency isn't an objective term there.
- **Data classification**: how sensitive the data is decides how it must be handled and who may see it.
- **Ownership**: who is accountable for a system or data set and makes its decisions.
- **Cost**, **scalability** (can it grow with demand?) and **environmental requirements** (heat, dust, space, or a site's rules).
- **Risk**: how much the choice adds, against the risk the business will accept.

## Example

A dental practice's booking system is full every Monday morning, and patients can't get through. Its maker offers a plan that adds capacity automatically when demand rises and shrinks it again after.

The practice is buying **scalability**: a system that grows with demand.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Data sovereignty, told apart from residency, classification and ownership |
| 2 | Data classification, told apart from cost, sovereignty and ownership |

Item 1: data sovereignty is the only right pick: Rosa's worry is that a foreign country's laws reach data stored there. Data residency is the tempting trap: the backups would indeed sit outside Australia, but no rule says where these records must stay, and Rosa's point is whose laws reach them; residency is where data sits, sovereignty whose laws reach it. Classification and ownership don't change with the country. Item 2: data classification is the only right pick: the manifests hold sensitive health information, and every staff account could read the shared area. Cost is Sam's reason, not Rosa's; sovereignty fails (same Australian region); ownership fails (who runs the area doesn't change who can read it).
