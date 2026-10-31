+++
key = "read-the-log"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "count only bdavies's fail lines, and stop at the first ok."
+++
# Read a sign-in log

## Concept

A sign-in log has one line per attempt, oldest first. Read it in columns: the time, the account, the result and where the attempt came from.

To answer a question about one account:

1. Look only at that account's lines.
2. Keep them in time order.
3. Count or compare what the question asks, and stop where it says to stop ("before the first success", "after 9 am").

A run of failures from one place, ending in a success, can mean someone guessed the password. It can also mean someone mistyped. The log shows the pattern; finding out which takes a question to the person.

## Example

A library's log:

```
time  user    result from
09:00 rpatel  fail   10.1.0.8
09:01 rpatel  fail   10.1.0.8
09:01 ahmed   ok     10.1.0.9
09:02 rpatel  ok     10.1.0.8
```

`rpatel` has **2** failures before the success.

## Try it

Larkspur's sign-in log for 8 am, Monday:

```
time  user     result from
07:58 nkovac   ok     10.20.1.15
08:02 bdavies  fail   203.0.113.7
08:02 bdavies  fail   203.0.113.7
08:03 lferraro ok     10.20.1.22
08:03 bdavies  fail   203.0.113.7
08:04 bdavies  fail   203.0.113.7
08:04 nkovac   fail   10.20.1.15
08:05 bdavies  fail   203.0.113.7
08:05 bdavies  ok     203.0.113.7
08:07 lferraro fail   10.20.1.22
08:07 lferraro ok     10.20.1.22
08:09 bdavies  ok     10.20.1.30
```

`bdavies` is Bec Davies, a dispatcher. How many failed sign-ins does `bdavies` have before the first success?

Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Go further

On your own computer, open a long text file and use the text search (often Ctrl+F or Cmd+F) to find every line with one word in it. That's the first step of reading any log.

## Check

The answer must be 5 (number match: 5, five, 5 failures, about 5). 7 fails: that counts every account's failures. 6 fails: that counts the success too.
