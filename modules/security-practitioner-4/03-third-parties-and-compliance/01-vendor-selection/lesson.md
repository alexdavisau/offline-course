+++
key = "vendor-selection"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Drivers' handheld scanners keep dying mid-shift in the cold rooms. Hugo doesn't know yet whether the fix is bigger batteries, heated cases or a different device, and he won't write requirements until he does. He wants suppliers to tell him what they have.

What should Hugo send them?"""
hint = "he isn't ready to buy, or to shortlist bidders. What does he still need?"

[[check.items.options]]
text = "an RFP, so each supplier proposes its fix and a price"
why = "An RFP answers requirements Hugo has written. He has none yet, so there's nothing to propose against."

[[check.items.options]]
text = "an RFQ for heated cases, the cheapest of the three"
why = "An RFQ compares prices for a fixed specification. Hugo hasn't chosen a fix, let alone specified one."

[[check.items.options]]
text = "an EOI, to list who wants to bid for the work"
why = "An EOI sorts out who wants to bid and can. Hugo doesn't yet know what the work is."

[[check.items.options]]
text = "an RFI, to learn what the market could offer him"
correct = true
why = "He knows the problem but not the possible answers, and buys nothing yet: a request for information."

[[check.items]]
label = "Item 2"
question = """Rosa has written down what Hollin's audit needs from a records tool: every medicine bay's readings kept for seven years, a report per depot, and sign-in through Larkspur's identity provider. She doesn't mind how a supplier meets that. She wants each to explain its approach and cost it.

Which document fits?"""
hint = "the requirements are settled, but the way to meet them is open. Which document asks for a way, not only a price?"

[[check.items.options]]
text = "an RFP: each says how it would, and its price"
correct = true
why = "Settled requirements, with the approach left to each supplier and priced: a request for proposal."

[[check.items.options]]
text = "an RFQ, since every requirement is already written"
why = "An RFQ fits when the thing to buy is fixed and only price differs. Rosa wants the approaches compared too."

[[check.items.options]]
text = "an RFI, since she doesn't yet know which tool to buy"
why = "An RFI comes before requirements exist. Rosa's are written."

[[check.items.options]]
text = "an EOI, since she wants to hear from many suppliers"
why = "An EOI only asks who wants to bid. It collects no approach and no price."

[[check.items]]
label = "Item 3"
question = """Kenji is one of two people scoring three bids to clean Larkspur's depots. One bidder's operations director is his brother-in-law. Kenji says he can score it fairly, and that bidder's price is the lowest anyway.

What should happen next?"""
hint = "the problem is Kenji's stake, not the bidder's bid. Who has to change what they do?"

[[check.items.options]]
text = "the bidder is dropped, so no one can suspect the result"
why = "The bidder has done nothing wrong. Dropping it would cost Larkspur the lowest price for Kenji's link."

[[check.items.options]]
text = "Kenji keeps scoring, as the lowest price will win anyway"
why = "Bids are scored on more than price, and it's his judgement that's in doubt, however fair he means to be."

[[check.items.options]]
text = "Kenji declares it, and someone else scores in his place"
correct = true
why = "A conflict of interest is declared and the person steps out of the decision. The bid is then scored on its merits."

[[check.items.options]]
text = "Kenji scores, then declares the link if that bidder wins"
why = "A conflict is declared before the decision. Declaring it after the result can't undo a biased score."
+++
# Choosing a supplier

## Concept

Before choosing a supplier, an organisation asks the market in writing. The document depends on what it already knows:

- **RFI** (request for information): it knows the problem, not the answers. Suppliers describe what they offer; nothing is bought yet.
- **EOI** (expression of interest): suppliers say whether they want to bid and can, so a long list becomes a shortlist.
- **RFP** (request for proposal): the requirements are written, and each supplier proposes its approach, with a price.
- **RFQ** (request for quote): the specification is fixed, and only prices are compared.

Then comes **due diligence** (Security basics' **Due diligence and due care**) on the front runners: finances, references, past breaches, independent reports and the suppliers they rely on.

A **conflict of interest** is a personal stake in the result, such as a relative at a bidder. The person declares it and steps out; the bidder isn't punished.

## Example

A school has chosen its new laptops down to the model, the memory and the three-year warranty. It sends the specification to three resellers and asks each for its price for 30.

The specification is fixed, and only prices differ: that's an **RFQ**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A problem with no requirements yet |
| 2 | Written requirements, open approach |
| 3 | A scorer with a relative at a bidder |

Item 1: an RFI is the only right pick. An EOI is the tempting trap, but sorting out who wants to bid comes after Hugo knows what the work is. An RFP and an RFQ need requirements or a specification he doesn't have.

Item 2: an RFP is the only right pick. An RFQ is the tempting trap: the requirements are written, but Rosa wants the approaches compared, not just the prices. An RFI comes before requirements, and an EOI collects neither approach nor price.

Item 3: Kenji declares the link and steps out is the only right pick. Dropping the bidder is the tempting trap: it removes the suspicion, but punishes a bidder that did nothing wrong. Scoring anyway, or declaring after the result, leaves the conflict in the decision.
