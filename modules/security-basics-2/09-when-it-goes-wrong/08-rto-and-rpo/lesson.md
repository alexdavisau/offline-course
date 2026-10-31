+++
key = "rto-and-rpo"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "find the last backup before 5 pm, then count the hours to the failure."
+++
# How long down, how much lost

## Concept

Two targets make continuity measurable:

- **RTO** (recovery time objective): the longest a system may be down before the harm is unacceptable. "Back within 8 hours."
- **RPO** (recovery point objective): the most data you can afford to lose, measured as time back to the last good copy. "No more than 1 hour of data lost."

The data lost in a failure is the time from the **last good backup** to the moment of failure. Everything entered in between is gone.

So backups must run at least as often as the RPO: with a 1-hour RPO, a backup every 4 hours can't meet it.

## Example

A school backs up its grades system every 4 hours: midnight, 4 am, 8 am, noon and so on. The system fails at 9.30 am.

The last good backup was at 8 am, so **1.5 hours** of data are lost.

## Try it

Larkspur backs up its booking system at midnight, 6 am, noon and 6 pm. The system fails at 5 pm.

How many hours of booking data are lost? Type a number in hours, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 5 (number match: 5, five, 5 hours, 5h, about 5). 1 fails: that counts forward to the next backup, which never ran. 11 and 17 fail: those count from 6 am or midnight, not the last backup before the failure.
