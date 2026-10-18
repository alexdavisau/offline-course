+++
key = "exceptions"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((option|statement|letter)\s+)?\(?\s*b\s*\)?'''
match = "regex"
hint = "look for all three: written down, approved by the owner, and an end date."
+++
# Exceptions

## Concept

Sometimes a policy or standard can't be met yet, for a good reason. An **exception** is permission to miss it for a while. A proper exception has three parts:

1. it's **written down**;
2. it's **approved by the owner** of the data, not by whoever wants it;
3. it **ends on a date**.

Without all three, it isn't an exception. It's just a broken standard that everyone has stopped noticing.

## Example

A library's standard: "Loan records are deleted after two years."

- "The branch manager, who owns the loan data, approved keeping 2023's loan records until 31 December 2026, for a council audit. The records officer deletes them then." A **proper exception**: written, approved by the owner, and it ends.
- "The archivist thinks they might come in handy." Not an exception: nobody approved it, and it never ends.

## Try it

Suppose the café's standard is "Backup copies of a table are deleted after two years", and `orders_2019_backup` is still kept. Ana Costa, the café manager, owns the café's data. Three reasons it might still be there:

- **(a)** "Ben says it's fine."
- **(b)** "Ana Costa approved keeping it until 30 June 2026 for the tax audit; Wei Zhang deletes it then."
- **(c)** "Kept forever, just in case."

Which is a proper exception? Type its letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: B, (b), b), b., option b, it's b, it is b). a (not the owner, no end date), c (no end date, no approval) and hedged answers such as "b or c" fail.
