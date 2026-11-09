+++
key = "qualitative-and-quantitative"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Kenji's finance team uses Larkspur's scale with a dollar band on each impact level: 4, major, is $100,000 to $500,000. He rates a payroll error that pays every driver twice in one run at likelihood 2 and impact 4, a score of 8.

What kind of analysis is Kenji's?"""
hint = "a dollar figure appears, but how did he arrive at the 4?"

[[check.items.options]]
text = "quantitative: the impact is in dollars"
why = "The band is labelled in dollars, but Kenji still picked a band and multiplied two ratings. Nothing was measured."

[[check.items.options]]
text = "categorisation, as it's a finance risk"
why = "Categorising would give the risk a kind, such as financial. Kenji has scored it."

[[check.items.options]]
text = "a key risk indicator for payroll errors"
why = "A KRI tracks a risk rising over time. A one-off score isn't one."

[[check.items.options]]
text = "qualitative: he chose a band on a scale"
correct = true
why = "Choosing a rating band, then multiplying ratings, is qualitative, even when the bands are labelled in dollars."

[[check.items]]
label = "Item 2"
question = """Rosa is preparing for Hollin's first audit. To find every risk that touches the contract's rules on health data, she has to read all 46 entries in the register, because nothing in an entry says which ones they are.

What would fix that?"""
hint = "she doesn't need the risks scored differently. She needs to find a kind of risk quickly."

[[check.items.options]]
text = "a dollar figure on every entry's impact"
why = "Pricing each entry tells Rosa how big each risk is, not which ones are about health-data rules."

[[check.items.options]]
text = "a category on each, such as regulatory"
correct = true
why = "Giving each risk a kind, such as legal and regulatory, lets Rosa see every one of that kind together: categorisation."

[[check.items.options]]
text = "a KRI for each risk Hollin will ask about"
why = "Rosa would still have to find those risks first. A KRI tracks a risk once you know which it is."

[[check.items.options]]
text = "rating every entry again on the scale"
why = "A fresh score changes how big each risk looks, not whether Rosa can find the health-data ones."

[[check.items]]
label = "Item 3"
question = """Ana's team asks how to rate the risk that a flaw in the tracking app shows customers' parcels to strangers. It has never happened at Larkspur, so there are no figures for how often, and the main harm would be to Hollin's trust and to Larkspur's name.

Which analysis suits this risk?"""
hint = "what would you measure from? Ask what the figures would rest on."

[[check.items.options]]
text = "quantitative, guessing once a year to be safe"
why = "A guessed rate dressed as a measurement gives a precise-looking figure with nothing behind it."

[[check.items.options]]
text = "quantitative, so the board sees dollars"
why = "Dollars help a board compare spending, but here they'd be invented: there's no history and no price for trust."

[[check.items.options]]
text = "qualitative, rated on Larkspur's scale"
correct = true
why = "No history to measure from, and harm to trust and reputation that's hard to price: rate it on the 1 to 5 scale."

[[check.items.options]]
text = "none until it's happened and been costed"
why = "Waiting for the loss before rating the risk leaves it untreated. Qualitative analysis works without a history."
+++
# Qualitative or quantitative

## Concept

Security basics' 1 to 5 scale is **qualitative** analysis: likelihood and impact are judged and given a rating. **Quantitative** analysis measures them instead: how many times a year, and how many dollars each time, from records and prices. (Every amount in this chapter is in Australian dollars.)

- Qualitative is quick, compares any kinds of risk, and covers harm that's hard to price, such as reputation or safety.
- Quantitative supports spending decisions, but only where there's something to measure from.

A rating band labelled in dollars ("4 = $100,000 to $500,000") is still qualitative: someone picks the band.

**Categorisation** gives each risk a kind, such as technical, operational, third-party, or legal and regulatory, so all of one kind can be seen together and patterns show. It isn't scoring.

## Example

A local council's parking machines were vandalised 12 times in the last two years. Its invoices show each repair cost about $1,500.

A count from records and a price from invoices: the council can analyse this risk **quantitatively**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A rating band labelled in dollars |
| 2 | Finding one kind of risk in the register |
| 3 | A risk with no history and no price |

Item 1: qualitative is the only right pick. Quantitative is the tempting trap: the band has dollars on it, but Kenji picked a band and multiplied ratings. He scored the risk rather than categorising it, and a one-off score isn't a KRI.

Item 2: a category on each entry is the only right pick. A dollar figure is the tempting trap, but pricing a risk doesn't say what kind it is; a KRI or a fresh score doesn't either.

Item 3: qualitative is the only right pick. Quantitative so the board sees dollars is the tempting trap, but with no history and no price for trust the dollars would be invented; a guessed rate is the same mistake, and waiting for a loss leaves the risk untreated.
