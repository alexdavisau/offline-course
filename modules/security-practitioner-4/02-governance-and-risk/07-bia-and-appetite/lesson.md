+++
key = "bia-and-appetite"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The BIA says the Brisbane depot's label printing can stop for at most 8 hours before trucks miss their slots. When `prn-bne-2` fails, it takes about 1 hour for the alert to reach Sam and for him to see what's wrong, then 3 hours to rebuild it from the gold image. Once it's back, the dock needs 2 hours to print the backlog.

Which RTO should the recovery plan promise?"""
hint = "the clock starts when the server fails, not when Sam starts the rebuild. And the plan has to be one the team can meet."

[[check.items.options]]
text = "8 hours, all the depot can bear"
why = "That's the MTD itself. With 2 hours of backlog to print after, a server back at 8 hours leaves trucks missing their slots."

[[check.items.options]]
text = "4 hours, from failure to service"
correct = true
why = "An hour to notice and diagnose plus 3 to rebuild is 4, which the team can meet, and 4 plus 2 hours of backlog is 6, inside the 8-hour MTD."

[[check.items.options]]
text = "3 hours, the time the rebuild takes"
why = "Downtime starts when the server fails. The hour before the rebuild starts counts, so 3 hours is a promise the team can't keep."

[[check.items.options]]
text = "2 hours, well inside what's tolerable"
why = "Shorter looks safer, but finding the fault and rebuilding take 4 hours. A promise that can't be kept isn't an objective."

[[check.items]]
label = "Item 2"
question = """A line in the register, after Ben's door alarms and the generator went in:

```
RISK 9    Brisbane cold room runs
          warm (above 8 °C)
Appetite  low for harm to medicines
Tolerance at most 30 minutes above
          8 °C in a year
Residual  about 50 minutes a year;
          L2 × I3 = 6, low
```

What should Ben tell Margaret?"""
hint = "compare the residual with the line that has a number in it, not with the score's band."

[[check.items.options]]
text = "past tolerance: treat it more, or she signs it off"
correct = true
why = "50 minutes a year is beyond the 30 Margaret tolerates. Management decides: another control, or a recorded acceptance by the person who can give it."

[[check.items.options]]
text = "nothing: a score of 6 is low on the scale"
why = "The band is low, but the register sets a measurable limit for this risk, and the residual breaks it."

[[check.items.options]]
text = "the appetite is breached, so the cold room must close"
why = "Appetite is the broad stance. Being over one risk's tolerance means more treatment or a decision, not shutting the business."

[[check.items.options]]
text = "the tolerance can be raised to 50 minutes a year to fit"
why = "Moving the limit to match the risk hides it. Only management can change a tolerance, and not just to make a gap disappear."

[[check.items]]
label = "Item 3"
question = """Margaret would accept the risk of keeping Hollin's delivery records on one server with no second copy: the BIA rates losing them as minor, as the depots don't need them once a load is delivered. Rosa points out that Hollin's contract requires Larkspur to produce any delivery record for its auditors for seven years.

What decides this?"""
hint = "Margaret owns the risk, but can she choose to ignore what Larkspur has signed?"

[[check.items.options]]
text = "Margaret's appetite, since she owns the risk"
why = "She owns the risk, but an appetite can't set aside a duty Larkspur has signed up to."

[[check.items.options]]
text = "the BIA, which rates the loss as minor"
why = "The BIA rated the harm to the depots' work. It didn't weigh the contract."

[[check.items.options]]
text = "the contract, which no appetite overrides"
correct = true
why = "Legal and regulatory duties set limits that appetite works inside. Losing the records would breach the contract, so a second copy isn't optional."

[[check.items.options]]
text = "the residual risk, which is already low"
why = "With one server and no copy, nothing reduces the risk. And a low score wouldn't excuse breaking the contract."
+++
# Impact, appetite and tolerance

## Concept

A **business impact analysis** (**BIA**, from **Business continuity and disaster recovery**) also finds, for each activity, the longest it can stop before the harm is serious. Many plans call that the **maximum tolerable downtime** (**MTD**); it's a teaching aid here, not an exam term. The RTO is counted from the failure, noticing it included, and must fit inside the MTD with time left after to catch up.

- **Risk appetite**: how much risk leadership will take on to reach its goals ("low for anything that harms medicines").
- **Risk tolerance**: the measurable limit for one risk ("at most 2 hours down a month"). It isn't on the exam's list either, but appetite questions turn on it.
- **Residual risk** (Security basics) is compared with both. Beyond tolerance, it's treated further or formally accepted.

**Management oversight** sets and reviews these, with **stakeholders involved**. **Regulatory** and **legal** duties bind whatever the appetite.

## Example

A vet clinic's BIA says its phone line can be down for at most 6 hours. Staff need 1 hour after it's back to ring the missed callers.

So the RTO, counted from the moment the line fails, must be at most 6 − 1 = **5 hours**, and only if the clinic can really notice, fix and restore it that fast.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | An RTO from the BIA's limit |
| 2 | A residual risk against appetite and tolerance |
| 3 | A contract against the appetite |

Item 1: 4 hours is the only right pick: 1 hour to notice and diagnose plus 3 to rebuild, and with 2 hours of backlog it ends at 6, inside the 8. 3 hours is the tempting trap: it leaves out the hour before the rebuild starts. 8 hours is the MTD itself, leaving no time for the backlog, and 2 hours can't be met.

Item 2: over tolerance, so more treatment or management's acceptance, is the only right pick. A low score is the tempting trap: the band is low, but the residual breaks the measurable limit. Closing the cold room overreacts, and raising the tolerance to fit hides the gap.

Item 3: the contract is the only right pick: a legal duty binds whatever the appetite. Margaret's appetite is the tempting trap; she owns the risk, but not a choice to break the contract. The BIA didn't weigh the contract, and the residual risk isn't low.
