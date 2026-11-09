+++
key = "legal-hold-and-retention"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A former customer asks Larkspur to erase everything it holds about her. On file are her account details, her saved delivery addresses and two years of invoices. Tax law says invoices must be kept for a set number of years, and hers aren't old enough to go.

What should Lucia's team do?"""
hint = "part of what she asked for is blocked, and part isn't. Does one decide for the other?"

[[check.items.options]]
text = "erase all of it, as her right outranks Larkspur's files"
why = "Her right gives way where a law requires a record to be kept, and the invoices are such records."

[[check.items.options]]
text = "keep all of it until the invoices' time is up"
why = "Only the invoices must be kept. Her account details and addresses have no rule keeping them."

[[check.items.options]]
text = "refuse the request, since part of it can't be done"
why = "The part that can be done should be. A refusal keeps data with no reason to keep it."

[[check.items.options]]
text = "keep the invoices, erase the rest, and tell her why"
correct = true
why = "A retention requirement beats erasure for the records it covers, and only those: keep the invoices, erase the rest, and explain."

[[check.items]]
label = "Item 2"
question = """Larkspur's retention schedule keeps delivery records for seven years, then deletes them. Hollin's contract says records of its medicines' journeys must be kept for ten. Sam is setting up next month's disposal run.

What should the run do?"""
hint = "two rules, two different sets of records. Does one have to win for everything?"

[[check.items.options]]
text = "delete at seven years, as Larkspur's schedule says"
why = "Larkspur's own schedule can't shorten what its contract with Hollin requires for Hollin's records."

[[check.items.options]]
text = "keep Hollin's records ten years, the rest seven"
correct = true
why = "Where two minimums apply, the longer one wins, but only for the records it covers. Everything else follows the schedule."

[[check.items.options]]
text = "keep every delivery record for ten years, to be safe"
why = "Keeping other customers' records three extra years keeps data the schedule says should go."

[[check.items.options]]
text = "put Hollin's records under a legal hold"
why = "A legal hold is for records a legal case may need, and lasts until it's lifted. No case is in sight; a contract's ten years is a retention minimum."

[[check.items]]
label = "Item 3"
question = """A court orders Larkspur to keep and hand over its records of a Hollin shipment spoiled at the Sydney depot, in a case between Hollin and its insurer. The only copies of Sydney's cold-room temperature log for 12 to 16 October are in the nightly backups, each deleted after 30 days.

What should Sam do?"""
hint = "Larkspur isn't being sued, but it has been ordered. Then ask how much the order reaches."

[[check.items.options]]
text = "let deletion run, as Larkspur isn't a party to the case"
why = "A court order binds whoever it's addressed to. Larkspur must keep and produce what it names."

[[check.items.options]]
text = "stop deleting every backup until the case ends"
why = "The order covers one week's records. Holding every backup keeps data the schedule says should go."

[[check.items.options]]
text = "keep the backups with those days; let the rest go"
correct = true
why = "A legal order, like a hold, beats routine deletion for what it covers, backups included, and no more."

[[check.items.options]]
text = "hand over what the live log still holds, then let them go"
why = "The live log no longer holds those days. The backups are the only copies the order can reach."
+++
# Legal holds and retention

## Concept

**The order of volatility** brought in the **legal hold**: deletion suspended for records a case may need. Two more duties:

- **Legal orders**: a court order, subpoena or warrant requiring records to be kept or handed over. It binds whoever it names, party or not.
- **Data retention requirements**: a law or contract setting the minimum time a record is kept.

They meet the other rules like this:

- A hold or an order beats the retention schedule (**Keep it only as long as needed**) and any erasure request for the records it covers, backups included, until lifted.
- A retention minimum beats an erasure request: keep what it needs, erase the rest, say why.
- Where two minimums apply to a record, the longer wins.
- When nothing requires a record, it goes on schedule.

Keep only what's covered: keeping everything "just in case" keeps data due to go.

## Example

A bakery put its 2023 emails with a flour supplier under a legal hold during a dispute over a contract. The emails were already past its two-year schedule. In October the dispute settled and the hold was lifted.

Nothing requires the emails any more, so they're deleted that week, on **schedule**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Erasure against a retention law |
| 2 | Two retention periods for different records |
| 3 | A court order against routine backup deletion |

Item 1: keep the invoices, erase the rest and explain is the only right pick. Keeping it all is the tempting trap, but the tax rule covers only the invoices. Erasing it all breaks the tax law, and refusing outright keeps data with no reason to.

Item 2: Hollin's records ten years and the rest seven is the only right pick. Ten years for everything is the tempting trap: safe for Hollin, but it keeps other customers' records past their time. Seven years for all breaks the contract, and a legal hold is for a case, not a contract's minimum.

Item 3: keep the backups holding those days is the only right pick. Stopping every backup's deletion is the tempting trap, but the order covers one week's records. Larkspur is bound though it isn't a party, and the live log no longer has those days.
