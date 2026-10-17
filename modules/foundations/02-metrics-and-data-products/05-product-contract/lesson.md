+++
key = "product-contract"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?fresh(ness)?(\s+(promise|one))?'''
match = "regex"
hint = "the numbers are right and anyone can open them. Which promise is left?"
+++
# A product's promises

## Concept

A data product's **contract** is what it promises the people who use it. Four promises cover most products:

| Promise | What it says |
|---|---|
| **Freshness** | how up to date the data is kept, such as "updated every hour" |
| **Meaning** | what each column and metric means |
| **Access** | who may use it |
| **Owner** | who to contact about it |

A broken promise is a defect, even when the data looks fine. (Alation records the owner as the product's *contact*.)

## Example

A gym's "Member engagement" product promises that the `visits` table counts **members' visits only**, not guest passes.

One week, guest passes start appearing in `visits`. The table loads on time, and anyone can still open it. But a column no longer means what the product said it means, so the **meaning** promise is broken.

## Try it

The café's "Café Sales" product promises its data is refreshed **by 7:00 each day**. Today's data arrived at 9:30. The numbers in it are right.

Which promise was broken: freshness, meaning, access or owner? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be freshness (also accepted: fresh, the freshness promise, the freshness one). Meaning, access and owner fail.
