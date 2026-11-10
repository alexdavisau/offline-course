+++
key = "privacy-rights"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A customer says Larkspur's record that she refused a delivery on 6 October is wrong: she was home all day. The driver's note says nobody answered, and Lucia's team needs a fortnight to go through the van's tracking. The monthly late-fee run is on Friday, and the customer doesn't want the record held against her before anyone knows which version is true.

What should Lucia's team do with the record?"""
hint = "nobody knows yet which version is true. What keeps the record safe without it counting against her?"

[[check.items.options]]
text = "correct it at once, since she says it's wrong"
why = "Correction fixes data shown to be wrong. Nobody knows yet whether it is, and the driver's note says otherwise."

[[check.items.options]]
text = "restrict its processing until it's resolved"
correct = true
why = "While accuracy is disputed, the data is kept but not used, late fees included: processing restriction. Then it's corrected, or used again."

[[check.items.options]]
text = "erase it, so it can't be held against her"
why = "Erasing it would also destroy what the check needs, and the record may yet prove right."

[[check.items.options]]
text = "opt her out of the late-fee run until it's done"
why = "Late fees aren't a choice she was offered, so there's nothing to opt out of. And the record would still count everywhere else."

[[check.items]]
label = "Item 2"
question = """Booking's sign-up form has one tick box, for a monthly offers email. Last year, without asking anyone, Larkspur also began choosing which offers each customer sees on the site from their delivery history. A customer who ticked the box writes: "Stop using my deliveries to decide what you show me."

Which right is he using?"""
hint = "was the use he's complaining about ever offered to him as a choice?"

[[check.items.options]]
text = "opting out of personalised offers on the site"
why = "Opting out withdraws a choice that was offered. Nobody was asked about the personalising, so he's objecting to it."

[[check.items.options]]
text = "the right to be forgotten, for his past deliveries"
why = "Erasure would stop the personalising, but he asked only for one use to end, not for his records to go."

[[check.items.options]]
text = "processing prevention, against the personalising"
correct = true
why = "He objects to a use Larkspur began on its own grounds, never offered as a choice: processing prevention. That use stops; the rest carries on."

[[check.items.options]]
text = "processing restriction, across his whole account"
why = "Restriction freezes all use while something about the data is checked. Nothing here is disputed."

[[check.items]]
label = "Item 3"
question = """The payroll provider handles Larkspur's pay data only as Larkspur's contract says. Its new terms add a line: it will also combine every customer's pay data, Larkspur's included, into a salary benchmark that it sells to employers.

For the benchmark, what is the provider?"""
hint = "who decides that the benchmark exists, and why?"

[[check.items.options]]
text = "a controller, as it chose that purpose itself"
correct = true
why = "Larkspur never asked for a benchmark. The provider chose that purpose, so for that use it's a controller, with a controller's duties."

[[check.items.options]]
text = "still Larkspur's processor, as the contract says"
why = "Roles follow what an organisation does, not what the contract calls it. Larkspur's instructions don't include a benchmark."

[[check.items.options]]
text = "a subprocessor, as it works for other employers"
why = "A subprocessor works for a processor, on its instructions. The provider is deciding its own use."

[[check.items.options]]
text = "the owner of the pay data, as it now sells it"
why = "Selling a product built from the data doesn't make the data the provider's. It stays Larkspur's to decide about, as controller."
+++
# Privacy rights

## Concept

**Data roles** named the controller and processor. People have rights over data about them, which the controller honours:

- **Right to be forgotten** (erasure): delete what's held about them.
- **Data correction**: fix what's wrong.
- **Processing restriction**: keep it, but use it for nothing while something about it is checked.
- **Processing prevention**: objecting to a use the organisation began on its own grounds, such as profiling. That use stops.
- **Opt-in or opt-out**: a choice the person was offered, such as a marketing tick box. Opt-out withdraws it.

Roles follow what an organisation does, not what its contract says: a processor using data for its own purpose is a controller for that use. **Ownership** doesn't move with storage: the data stays the controller's.

Europe's GDPR gives most of these rights under its own names (erasure, rectification, restriction, objection). Australia's Privacy Act gives a right to correction.

## Example

A sports club keeps its members' list in an online membership service. A member moves house and asks the club to update her address.

She is using her right to **data correction**. The club, as controller, makes the change; the service carries it out.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A record disputed but not yet checked |
| 2 | Objecting to one use of a customer's data |
| 3 | The payroll provider's role for a new use |

Item 1: restriction is the only right pick. Correction is the tempting trap, but nobody yet knows whether the record is wrong. Erasure would destroy what the check needs, and late fees aren't a choice she was offered, so there's nothing to opt out of.

Item 2: processing prevention is the only right pick. Opting out is the tempting trap, but the personalising was never offered as a choice: Larkspur began it on its own grounds, so he objects to it. Erasure goes further than he asked, and nothing is disputed, so restriction doesn't fit.

Item 3: a controller, for that use, is the only right pick. Still a processor is the tempting trap: the contract says so, but roles follow what an organisation does. A subprocessor works on a processor's instructions, and selling a benchmark doesn't make the provider the data's owner.
