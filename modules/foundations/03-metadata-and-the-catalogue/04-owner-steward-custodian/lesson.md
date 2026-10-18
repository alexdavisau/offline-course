+++
key = "owner-steward-custodian"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((the|a|an)\s+)?(data\s+)?custodian(\s+role)?'''
match = "regex"
hint = "who looks after the technology that holds the data, rather than its meaning or who may use it?"
+++
# Owner, steward and custodian

## Concept

Three roles look after a set of data, each with its own job:

| Role | Job |
|---|---|
| **Owner** | accountable for the data; decides who may use it |
| **Steward** | looks after its meaning and quality day to day, and answers questions about it |
| **Custodian** | runs the technology that stores and moves it |

One person can hold more than one role. What matters is that each job has a name next to it. The owner of a metric in **Metrics and data products** is this accountable owner; the day-to-day questions go to the steward. (In Alation, the people who steward a table are listed in the *Stewards* field on its catalog page.)

## Example

A gym's member data:

- the **fitness manager** owns it: she decides who may see members' details;
- a **data analyst** stewards it: he fixes the class names and answers questions;
- the **platform team** is its custodian: they keep the database running.

## Try it

**Wei Zhang**, an IT contractor, keeps the café's database running and handles its backups.

Which role is Wei's: owner, steward or custodian? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be custodian (also accepted: the custodian, a custodian, data custodian). Owner and steward fail.
