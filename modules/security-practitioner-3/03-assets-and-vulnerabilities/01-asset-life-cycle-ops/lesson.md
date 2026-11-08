+++
key = "asset-life-cycle-ops"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Kenji's finance team wanted four tablets before the Hollin audit. A team member paid for them on a company card at an online shop and set them up at home. IT first heard of them when one asked for the office Wi-Fi password: none had Larkspur's device management on it, and nobody had checked who the seller was.

Where did Larkspur's asset life cycle break down first?"""
hint = "IT did notice the tablets in the end. Go back to the moment they came into Larkspur's hands: what should have happened then?"

[[check.items.options]]
text = "monitoring/asset tracking: nothing on the network spotted the tablets for weeks"
why = "Something did spot them, when one asked for the Wi-Fi; and the tablets had already skipped every check before they reached the network."

[[check.items.options]]
text = "assignment/accounting: nobody was named as owner of the four tablets"
why = "True, but a later gap: tablets that never came through the approved channel never reach the step where an owner is recorded."

[[check.items.options]]
text = "acquisition/procurement: the purchase went round the supplier and order checks"
correct = true
why = "A purchase through procurement uses a checked supplier and puts each device on the inventory and under management from day one; going round it is where everything after went wrong."

[[check.items.options]]
text = "planning/scoping: nobody worked out how many tablets the team really needed"
why = "How many isn't the problem here: the right number came from an unchecked seller with no management on them."

[[check.items]]
label = "Item 2"
question = """The Hollin auditor asks Rosa which Larkspur laptops may hold Hollin's delivery records, so those can be checked for full-disk encryption first. Larkspur's inventory lists each laptop's tag, model, the person who has it and the depot it's at. Rosa can't answer from it.

Which gap stops her?"""
hint = "the auditor isn't asking where the laptops are or who uses them. What would the inventory need to say about the data each one may hold?"

[[check.items.options]]
text = "no classification was set for each laptop at the time it was handed out"
correct = true
why = "A classification records the most sensitive data a device may hold. With it, Rosa could list every laptop allowed to hold Hollin's records straight from the inventory."

[[check.items.options]]
text = "no owner was recorded to answer for each laptop when it was handed out"
why = "An owner answers for the asset, but naming one doesn't say what data it may hold: Rosa would still have to ask laptop by laptop."

[[check.items.options]]
text = "no certificate was kept for the laptops wiped and sold off last year"
why = "That would matter for laptops that left Larkspur, not for working out which of today's laptops hold Hollin's records."

[[check.items.options]]
text = "some of the laptops were bought from a supplier outside the usual process"
why = "Even laptops bought properly would leave the same gap: nothing in the inventory says which may hold Hollin's data."

[[check.items]]
label = "Item 3"
question = """In June two old dock-office PCs went to a recycler. One of them had held Hollin's delivery notes. The recycler's invoice says "data destroyed, 2 units" and nothing more. The Hollin auditor wants evidence that this PC's drive can't be read by anyone.

What's missing?"""
hint = "the invoice says something was done, to something. Which record would tie the work to that one drive?"

[[check.items.options]]
text = "an owner for the two PCs, named before they left the dock office"
why = "An owner would answer for the PCs, but the auditor's question is about proof that one drive was destroyed."

[[check.items.options]]
text = "a classification on the PC, saying it held Hollin's delivery notes"
why = "Larkspur already knows which PC held Hollin's notes; knowing that doesn't prove its drive was destroyed."

[[check.items.options]]
text = "a purchase record showing the recycler was an approved supplier"
why = "Choosing a checked recycler helps, but even an approved one must hand back proof for each drive."

[[check.items.options]]
text = "a disposal certificate that lists each drive by its serial number"
correct = true
why = "Decommissioning ends with a certificate of sanitisation or destruction for each drive, by serial number: that's the evidence an auditor can check."
+++
# Running the asset life cycle

## Concept

Security basics' **Know what you have** gave the life cycle in four words. The exam splits it into five stages, and each one should leave a record someone can check:

| Stage | What it records |
|---|---|
| **Planning/scoping** | what's needed, and what data it will hold |
| **Acquisition/procurement** | the purchase, through the approved process: a checked supplier and the security needs written into the order |
| **Assignment/accounting** | an asset tag, an **owner** (who answers for it) and a **classification** (the most sensitive data it may hold) |
| **Monitoring/asset tracking** | the inventory kept true: devices checking in, and what's on the network compared with what's recorded (**enumeration**) |
| **Disposal/decommissioning** | storage **sanitised** or destroyed, and a **certificate** for each drive as proof |

A gap at one stage often shows up at a later one, so ask where the record should first have been made.

## Example

A school's inventory lists 30 laptops in its library trolley. Each term the laptops check in to the school's device management server; this term only 28 did.

That's a catch at **monitoring/asset tracking**: the inventory says two laptops exist, but nothing has seen them. The school's next step is to find them, or mark them lost and lock them from the server.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Tablets bought on a card and set up at home |
| 2 | An auditor asking which laptops may hold a customer's records |
| 3 | A recycler's invoice for two old PCs |

Item 1: acquisition/procurement is the only right pick: the purchase skipped the checked supplier and the order, so the tablets never entered the inventory or device management. The missing owner is the tempting trap (true, but it follows from the purchase); monitoring did spot them in the end; how many to buy wasn't the problem.

Item 2: no classification is the only right pick: nothing says which laptops may hold Hollin's data. No owner is the tempting trap (an owner answers for a laptop, but doesn't say what's on it); the disposal certificate and the purchase route don't answer the question.

Item 3: a disposal certificate by serial number is the only right pick: it ties the destruction to that drive. A classification is the tempting trap (Larkspur already knows which PC held the notes); an owner and an approved recycler don't prove the drive was destroyed.
