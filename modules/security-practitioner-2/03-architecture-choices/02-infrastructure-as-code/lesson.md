+++
key = "infrastructure-as-code"
work_area = "answer"

[check]
type = "answer"
expected = "7"
match = "number"
hint = "encryption protects what's on the provider's disks; it doesn't decide who may ask for a file. Which line does?"
+++
# Infrastructure as code

## Concept

**Infrastructure as code** (IaC) describes servers, networks and storage in text files, which a tool reads to build them. So infrastructure gets code's habits: each change is reviewed before it's applied, every version is kept, and one file builds the same thing every time.

That cuts both ways. A mistake in the file is copied to every place it's deployed. And if someone changes the real thing by hand, it no longer matches its file: that's **drift**. The next run may quietly undo the hand fix, and the hand change was never reviewed.

To review a file, read each setting for what it allows. Look for settings that widen access, such as the wildcard `"*"`, which means anyone; for protections switched off; and for secrets written in plain text.

## Example

A school's file for the store that holds its reports:

```
1 store "reports" {
2   location   = "australia"
3   encryption = "off"
4   readers    = ["teachers"]
5 }
```

Line 4 lets only the teachers' group read the reports. Line 3 leaves them unencrypted on the provider's disks: anyone who got hold of those disks could read them, but no one gets access to the store through that line. Asked which line weakens protection at rest, the answer is **3**.

## Try it

Sam's IaC file for the store that holds the booking system's manifests. The number at the start of each line is its line number, not part of the file:

```
 1 store "manifests" {
 2   location    = "australia"
 3   encryption  = "off"
 4   versioning  = true
 5   access {
 6     readers   = ["booking-app"]
 7     anonymous = "read"
 8     writers   = ["booking-app"]
 9   }
10   log_reads   = false
11   keep_years  = 7
12 }
```

More than one line here weakens the store. Which line lets anyone on the internet download the manifests?

Type the line's number on its own, a whole number without the word "line" (not the setting's name), then press **Check**. Press **Reset** to clear your answer.

## Hint

Three lines are worth a comment in Sam's review, but only one decides who may read the files.

## Check

The answer must be 7, as a number (7, seven): `anonymous = "read"` lets anyone with no account at all read the store, so anyone on the internet can download the manifests. 3 fails: encryption off leaves the files readable on the provider's disks, but gives no one access to the store. 6 fails: readers are only the booking app. 10 fails: reads go unlogged, which hides a download but doesn't allow one. 8, the line below, fails. The setting's name (`anonymous`) and "line 7" aren't read as a number, as the Try it says.
