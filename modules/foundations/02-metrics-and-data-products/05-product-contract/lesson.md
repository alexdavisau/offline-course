+++
key = "product-contract"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?fresh(ness)?(\s+promise)?'''
match = "regex"
hint = "this one is about when the data arrived, not what it says."
+++
# A product's promises

## Concept

A data product's **contract** is what it promises the people who use it. Four promises cover most products:

| Promise | What it says |
|---|---|
| **Freshness** | when the data is updated, such as "by 7:00 each day" |
| **Meaning** | what each column and metric means |
| **Access** | who may use it |
| **Owner** | who to contact about it |

A broken promise is a defect, even when the data looks fine. Late data can look perfectly normal: it's just yesterday's. (Alation's word for the package is the same: *data product*.)

## Example

A gym's "Member engagement" product promises that the `visits` table counts **members' visits only**, not guest passes.

One week, guest passes start appearing in `visits`. The table loads on time, and anyone can still open it. But a column no longer means what the product said it means, so the **meaning** promise is broken.

## Try it

The café's "Café Sales" product promises its data is refreshed **by 7:00 each day**. Today's data arrived at 9:30. The numbers in it are right.

Which promise was broken: freshness, meaning, access or owner? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be freshness (also accepted: fresh, the freshness promise). Meaning, access and owner fail.
