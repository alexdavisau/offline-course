+++
key = "incremental-restore"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "an incremental holds only one night's changes: count the full and every link of the chain up to the failure."
+++
# Incremental restore

## Concept

An incremental restore is a **chain**: the full first, then each incremental in the order it was made. Every link matters. If Tuesday's incremental is unreadable, Wednesday's can't be applied, and the data stops at Monday night.

So a backup plan sets four more things:

- **Retention**: how long sets are kept. Keep whole chains: a full deleted while its incrementals remain leaves them useless.
- **Immutability**: sets that can't be changed or deleted by anyone, administrators included, until a set date, so ransomware or an attacker with stolen admin rights can't destroy them.
- **Scope**: what's included: data, but also configurations, keys and the steps to rebuild.
- **Restoration testing**: restoring for real, on a schedule, and timing it against the RTO.

Incrementals are the quickest to make and the slowest to restore; differentials sit in between.

## Example

A community radio station backs up its music library in full every Wednesday night and incrementally every other night. The server fails on a Tuesday morning.

The restore loads Wednesday's full, then Thursday's, Friday's, Saturday's, Sunday's and Monday's incrementals, in that order: **6** sets, and one unreadable set would cut the chain there.

## Try it

The tracking app's database has a full backup every Sunday night and an incremental every other night. It fails at 9.40 am on a Thursday.

How many backup sets must Sam restore to get back the latest data? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Write the nights from the full to the failure, and count each backup the chain needs.

## Check

The answer must be 4, as a number (4, four, 4 sets): Sunday's full, then the Monday, Tuesday and Wednesday night incrementals, in that order. 2 fails (that's the count for differentials, as in **Backup types**: an incremental holds only its own night's changes); 3 fails (Wednesday night's incremental, or the full, left out); 5 fails (Thursday night's backup never ran); 1 fails (the full alone misses three nights).
