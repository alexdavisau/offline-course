+++
key = "backout-or-fail-forward"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "At 2.40 am, halfway through a database upgrade in a maintenance window that ends at 4 am, the upgrade fails a check with an error nobody on the team has seen before. Restoring the 1 am backup, tested last week, takes 50 minutes. What now?"
hint = "can you get back to a known-good state before the window closes?"

[[check.items.options]]
text = "back out to the 1 am state inside the window"
correct = true
why = "The restore takes 50 minutes and 80 are left, while nobody knows the fix: backing out returns to a known-good state before people need the system."

[[check.items.options]]
text = "fail forward: keep trying fixes until it works"
why = "Failing forward makes sense when going back is worse or impossible, and the fix is known. Here neither is true, and the window is running out."

[[check.items.options]]
text = "start the upgrade again from the beginning"
why = "Starting again repeats a step that just failed, with no fix known, and eats the time the backout needs."

[[check.items.options]]
text = "restore the backup after the window, in the morning"
why = "The backup is the right tool, but after 4 am people need the system: back out inside the window."
+++
# Back out or fail forward

## Concept

A change is done in a **maintenance window**: an agreed time when downtime does least harm, often overnight. It's planned with **test results** from a trial run, and follows **standard operating procedures** (**SOPs**): written, step-by-step instructions for routine work.

Before it starts, it needs a **backout plan**: how to return to the last good state if it goes wrong, such as restoring a tested backup. The backout must fit inside the window.

Sometimes going back is worse than pushing on: the old version can't read data the change has already converted, say. Then the team may **fail forward**: carry on to a fix rather than reverse.

The rule of thumb: if you can get back to a known-good state in time, and the fix is unknown, back out.

## Example

A community radio station is moving its music library to new software. Halfway through, the old software's files have already been converted and can't be read by it any more. One track list fails to import, and the fix (re-import that list) is known and takes ten minutes.

Going back isn't possible and the fix is known, so the station **fails forward**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Backing out to the 1 am state is the only right pick: the 50-minute restore, started at 2.40, ends at 3.30, inside the window, and nobody knows the fix. Failing forward is the tempting wrong one. Starting again from the beginning fails (it repeats the failure with no fix), and so does restoring after the window (people need the system by then).
