+++
key = "backup-types"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "a differential holds everything since the last full, so how many differentials does a restore need?"
+++
# Backup types

## Concept

Security basics' backups come in three types:

- **Full**: everything. Slowest to make, simplest to restore.
- **Incremental**: only what changed since the **last backup of any type**. Quick to make; a restore needs the full and **every** incremental since it.
- **Differential**: everything changed since the **last full**. It grows each day; a restore needs the full and only the **latest** differential.

A **snapshot** is a picture of a disk or virtual machine at one moment. It usually sits on the same storage, so it isn't a backup until it's copied somewhere else. **Replication** copies each change to another place as it happens: good for availability, but it copies deletions too.

**Counting sets to restore:** the full is one set, and each later backup the restore needs is one more. Backups run at night, so after a failure one morning, the night before is the latest backup.

## Example

A school backs up its grades server in full every Saturday night and incrementally every other night. The server fails on a Tuesday morning.

Saturday's full, then Sunday's and Monday's incrementals: **3** sets.

## Try it

Larkspur's file server at head office has a full backup every Sunday night and a differential every other night. It fails at 10 am on a Thursday.

How many backup sets must Sam restore to get back the latest data? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Find the last full, then ask which differential holds everything since it.

## Check

The answer must be 2, as a number (2, two, 2 sets): Sunday's full, then Wednesday night's differential, which already holds everything changed since Sunday. 4 fails (Sunday's full and the Monday, Tuesday and Wednesday backups: that's the count for incrementals, the Example's type); 3 fails (one differential too many, or the full forgotten and Monday to Wednesday counted); 1 fails (the full alone, or the differential alone, can't give the latest data); 5 fails (Thursday night's backup never ran).
