+++
key = "privacy-rights"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A customer says Larkspur's record that she refused a delivery is wrong. Lucia's team thinks it's right, and checking the driver's notes will take a fortnight. Until that's settled, the customer asks Larkspur not to use the record for anything, the monthly late-fee run included.

What should Lucia's team do with the record?"""
hint = "nobody knows yet whether the record is wrong. What lets it survive the check without being used?"

[[check.items.options]]
text = "correct it at once, as she disputes it"
why = "Correction fixes data shown to be wrong. Nobody knows yet whether it is."

[[check.items.options]]
text = "restrict it: keep it, but use it for nothing until settled"
correct = true
why = "While accuracy is disputed, the data is kept but not used: processing restriction. Then it's corrected, or used again."

[[check.items.options]]
text = "erase it, since she objects to any use of it"
why = "She wants it settled, not gone. Erasing it would also destroy what the check needs."

[[check.items.options]]
text = "opt her out of the late-fee run, and keep using it elsewhere"
why = "She asked for no use at all while it's checked, not just one use stopped."

[[check.items]]
label = "Item 2"
question = """A customer who books every week reads that the booking site picks the offers it shows him from his delivery history. He's happy to keep getting the monthly offers email he signed up for, and to keep his account. He doesn't want his history used to choose what he's shown.

Which right is he using?"""
hint = "he wants the email and the account. What's left that he objects to?"

[[check.items.options]]
text = "opting out of the monthly offers email"
why = "He wants to keep the email. His objection is to one other use of his data."

[[check.items.options]]
text = "the right to be forgotten, for his history"
why = "He wants his deliveries kept and his account to work. Only one use bothers him."

[[check.items.options]]
text = "processing prevention, for that one purpose"
correct = true
why = "He objects to one kind of processing, profiling for offers, while the rest carries on: processing prevention."

[[check.items.options]]
text = "processing restriction, across his whole account"
why = "Restriction freezes all use while something is settled. He wants everything else to go on as before."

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
why = "Selling a product built from the data doesn't make the data the provider's. It remains Larkspur's staff's, under Larkspur's control."
+++
# Privacy rights

## Concept

**Data roles** named the controller and the processor. The people it's about have rights, which the controller must honour:

- **Right to be forgotten** (erasure): delete what's held about them.
- **Data correction**: fix what's wrong or out of date.
- **Processing restriction**: keep the data, but use it for nothing while a dispute is settled.
- **Processing prevention**: stop one use, such as profiling, while the rest goes on.
- **Opt-in or opt-out**: opt-in asks before a use starts; opt-out lets someone stop one, such as marketing email.

Roles follow what an organisation does, not what its contract calls it. A processor that starts using data for its own purpose is a controller for that use. **Ownership** doesn't move with storage: the data stays the controller's to decide about.

Europe's GDPR names most of these rights. Australia's Privacy Act gives a right to correction.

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

Item 1: restriction is the only right pick. Correction is the tempting trap, but nobody yet knows whether the record is wrong. Erasure would destroy what the check needs, and opting out of one use isn't what she asked.

Item 2: processing prevention is the only right pick. Opting out is the tempting trap, but he wants to keep the email; it's the profiling he objects to. He wants his history kept (no erasure) and everything else to go on (no restriction).

Item 3: a controller, for that use, is the only right pick. Still a processor is the tempting trap: the contract says so, but roles follow what an organisation does. A subprocessor works on a processor's instructions, and selling a benchmark doesn't make the provider the data's owner.
