+++
key = "data-handling"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin's delivery details are stored only in Australia, as its contract requires. Last year a driver left a phone in a taxi on holiday overseas, still signed in to the tracking app. Hollin now asks that the app refuse to show any patient's details on a phone that is outside the states Larkspur delivers in.

Which control is Hollin asking for?"""
hint = "storage was already in Australia. What's new is about the phone, not the servers."

[[check.items.options]]
text = "data residency: the details must stay within Australia"
why = "Residency is about where the data is stored, and that rule is already met. The lost phone was the problem."

[[check.items.options]]
text = "geofencing: access decided by where the device is at the time"
correct = true
why = "Geofencing decides access by the device's location. Where the data is stored was already settled."

[[check.items.options]]
text = "data placement: the details go only on Australian servers"

[[check.items.options]]
text = "data sovereignty: no other country's laws may ever reach them"

[[check.items]]
label = "Item 2"
question = """Before Hollin's audit, Rosa lists every place its delivery records exist: the booking database, its nightly backups, the drivers' phones and a test server Ana set up last month in the cloud provider's overseas region. The test server breaks Hollin's contract, so Sam moves that copy back to Australia.

Which data-handling practice found the problem?"""
hint = "the question asks what found it, not what fixed it."

[[check.items.options]]
text = "data placement: deciding which region should hold each copy"
why = "Placement is the decision Sam acts on to fix it. Rosa's list, which found the stray copy, is data location."

[[check.items.options]]
text = "marking and labelling: every copy carries Hollin's label"

[[check.items.options]]
text = "data location: knowing where every copy of it actually is"
correct = true
why = "A rule about where data must sit can only be checked once you know where every copy is. Rosa's list is data location."

[[check.items.options]]
text = "geofencing: the overseas region can't open the records"
+++
# Data handling

## Concept

**Data handling** covers where data may go and what goes with it. **Classify and label data** taught **marking and labelling**: the label travels with the data, so whoever holds a copy knows its rules. Beyond that:

- **Data location**: where data physically sits, which decides the rules that reach it, and knowing where every copy is (databases, backups, test servers, phones). **Business considerations** called a rule about it residency; data location is how you show you keep it.
- **Data placement**: deciding where data should go by its classification: which system, region or network segment holds it, and which never may.
- **Geofencing**: allowing or refusing access by where the device is, from its location or its network, so data can't be opened outside an area.
- **Endpoints**: laptops and phones carry copies away from the servers, so labels, encryption and geofencing have to reach them too.

## Example

A local council keeps its rates records in its own data centre. Before moving them to the cloud, it decides the records may sit only in an Australian region, on a network segment reached only by the rates team.

That decision is **data placement**: choosing where data goes by how sensitive it is.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Refusing access by where a device is |
| 2 | The practice that finds where every copy of data is |

Item 1: geofencing is the only right pick: Hollin wants access to depend on the phone's location, and storage was already in Australia. Data residency is the tempting trap (the storage rule, already met); placement is where the data goes; sovereignty is whose laws reach it. Item 2: data location is the only right pick: Rosa's list of every copy found the overseas test server. Data placement is the tempting trap (the decision that fixed it); labelling and geofencing don't find copies.
