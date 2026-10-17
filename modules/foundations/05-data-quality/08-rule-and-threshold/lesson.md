+++
key = "rule-and-threshold"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it\s+)?fail(s|ed)?(\s+the\s+(check|threshold))?'''
match = "regex"
hint = "work out the share as a percentage, then compare it with the threshold."
+++
# A rule and its threshold

## Concept

A **rule** turns a dimension into a test you can run, such as "`email` is not blank".

A **threshold** says how much failure you'll tolerate before the rule counts as failed, such as "at least 95% of rows not blank". "At least" includes the number itself.

Write rules for real risks, the ones a use depends on, not for every column. (In Alation, a rule is a *Data Quality check*, and its threshold is a *quality threshold*.)

## Example

A gym's rule: `email` is not blank. Threshold: at least 95%.

- Measured 95%: **passes**. 95 is at least 95.
- Measured 92%: **fails**.

## Try it

A café rule: `email` is not blank. Threshold: at least 90%. Measured: 8 of 10 rows have an email.

Does the rule pass or fail? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be fail (also accepted: fails, failed, it fails). Pass fails: 8 of 10 is 80%, below 90%.
