+++
key = "race-conditions"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Larkspur's booking app checks that a dock slot is free, waits while the customer pays, then books the slot. On busy mornings two customers sometimes pay for the same slot at the same moment, and both are booked into it.

Ana is offered four changes. Which one fixes the flaw?"""
hint = "a shorter gap, or one more look, still leaves a moment between checking and booking."

[[check.items.options]]
text = "claim the slot before payment in one step that fails if it's taken"
correct = true
why = "The claim is the check: it only succeeds while the slot is still free, so a second customer finds it taken and nothing can slip in between. If the payment fails, the slot is freed."

[[check.items.options]]
text = "speed up the payment page, so the gap between the check and the booking is a few milliseconds"
why = "A shorter gap makes a clash rarer, not impossible: two requests can still land inside it. The check and the booking must become one atomic action."

[[check.items.options]]
text = "check once more that the slot is still free just before booking it, after the payment"
why = "A second check is still a check followed by a separate booking, so the same gap opens after it."

[[check.items.options]]
text = "check the slot number for injection before running the booking query"
+++
# Race conditions

## Concept

In a **race condition**, the result depends on the timing of two things running at once. One kind is **time-of-check to time-of-use** (**TOCTOU**): a program checks something (the **time of check**), acts on it later (the **time of use**), and meanwhile it changes.

```
check: is seat 4 free?  yes
   (another order books seat 4)
use:   sell seat 4
```

Two people now hold seat 4. A shorter gap makes it rarer, not impossible. The fix makes the check and the use **atomic**, a single action nothing can come between: a lock, or one database action that succeeds only while the seat is free.

The objectives also list a **malicious update**: harmful code sent through a trusted update channel. Signatures stop fake or tampered updates, but a build poisoned at the maker is signed as normal. Against that: makers who secure their builds, staged rollouts, and watching the first machines.

## Example

A sports club's online shop checks that one signed jersey is left, takes the payment, then marks the jersey sold. Two fans buy at the same second: both pass the check, both pay, and one jersey can't go to both.

That's a **TOCTOU** race: the stock changed between the check and the sale.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Claiming the slot in one step that fails if it's taken is the only right pick: the claim succeeds only while the slot is free, so the check and the booking can't be split. A faster payment page is the tempting trap (the gap shrinks, the race stays). Checking again before booking fails: it's another check followed by a separate booking. Checking for injection fails: the flaw is timing, not a crafted input.
