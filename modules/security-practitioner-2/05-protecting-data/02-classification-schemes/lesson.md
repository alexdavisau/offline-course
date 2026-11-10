+++
key = "classification-schemes"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Every Larkspur van carries its printed run sheet in the window, and customers see the same suburbs and stop times on the tracking page, so the run sheets are labelled public. Last Tuesday the run-sheet database was lost for four hours, and no van left the Geelong depot until it was back.

Which label, beside public, records what Tuesday showed?"""
hint = "on Tuesday, did someone see the data, or could nobody use it?"

[[check.items.options]]
text = "restricted: losing it did the depot more harm than anything"
why = "Restricted is about exposure: the data most harmful to see. Seeing a run sheet harms no one; losing it stopped the depot."

[[check.items.options]]
text = "confidential: run sheets should never have been public"

[[check.items.options]]
text = "critical: the depot can't work without it, secret or not"
correct = true
why = "Critical rates how badly the business needs the data available, not how secret it is. Public and critical can sit together."

[[check.items.options]]
text = "sensitive: it shows where the vans will be all day long"

[[check.items]]
label = "Item 2"
question = """Larkspur is tendering to carry medical supplies for a government department. The tender says files marked under the government's classification scheme may be handled only by staff with a security clearance. Joy is sorting the tender pack's files by their markings.

Which pair of markings could only come from the government's scheme?"""
hint = "one word in the options appears in both families. Which words belong to only one?"

[[check.items.options]]
text = "SECRET and TOP SECRET"
correct = true
why = "Secret and top secret are government levels only. Confidential is in both families, so on its own it can't tell Joy where a file came from."

[[check.items.options]]
text = "CONFIDENTIAL and RESTRICTED"
why = "Confidential is used by both families, and restricted is a commercial label."

[[check.items.options]]
text = "CONFIDENTIAL and SENSITIVE"

[[check.items.options]]
text = "CRITICAL and CONFIDENTIAL"
why = "Confidential is in both families, and critical is a commercial label."
+++
# Classification schemes

## Concept

**Classify and label data** sorted data by the harm its exposure would cause. Labels come in two families:

- **Government** schemes rank harm to a nation: **top secret**, then **secret**, then **confidential**, the lowest classified level in the objectives' list (Australia's own scheme dropped it in 2018). Handling them needs a clearance.
- **Commercial** schemes rank harm to a business. Common labels: **restricted** (the most harmful to expose), **confidential**, **sensitive** (often personal or private details), **public** (no harm if seen) and **critical**, which rates how badly the business needs the data available, not how secret it is.

A word in both families doesn't carry the same rules: a government's confidential is a classified level; a company's confidential is a label the company defines.

Larkspur's four levels (public, internal, confidential, restricted) are a commercial scheme. Critical can sit beside any of them, because secrecy and availability are separate questions.

## Example

A community radio station labels its donor list **sensitive**, since it holds people's names and home addresses, and its program schedule **public**.

Neither is critical: if the donor list were lost for a day, the station would still go to air.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The commercial label for data that must stay available |
| 2 | Telling government markings from commercial ones |

Item 1: critical is the only right pick: Tuesday showed the depot can't work without the run sheets, though anyone may see them. Restricted is the tempting trap (it's about harm from exposure, not loss); confidential and sensitive are about who may see the data, and the run sheets are rightly public. Item 2: secret and top secret is the only right pick: both are government levels only. Confidential appears in both families, so every pair holding it is a trap; restricted, sensitive and critical are commercial labels.
