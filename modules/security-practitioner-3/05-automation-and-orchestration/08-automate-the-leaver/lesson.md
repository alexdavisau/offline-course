+++
key = "automate-the-leaver"
work_area = "editor"
editable = ["leaver.sh", "hr.csv", "accounts.csv"]
project = true
builds_on = ["desired-state-script", "guardrails-and-risks", "add-a-guardrail"]

[check]
type = "criteria"

[[check.items]]
name = "right accounts found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" found"]
timeout_secs = 20

[[check.items]]
name = "dry run changes nothing"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" dry"]
timeout_secs = 20

[[check.items]]
name = "apply writes the list"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" apply"]
timeout_secs = 20

[[check.items]]
name = "mass change refused"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" refused"]
timeout_secs = 20

[[check.items]]
name = "blank statuses ignored"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" blank"]
timeout_secs = 20

[run]
cmd = ["sh", "-c", "echo '== dry run'; bash leaver.sh hr.csv accounts.csv; echo \"exit code: $?\"; echo '== with --apply'; bash leaver.sh hr.csv accounts.csv --apply; echo \"exit code: $?\"; if [ -f disabled.txt ]; then echo '== disabled.txt'; cat disabled.txt; fi"]
+++
# Project: automate the leaver

## Concept

This is the chapter's project. There's no new idea in it, apart from one sentence in the Try it: you'll build the leaver job Tom wants, with **Write a drift report**'s care over exit codes and **Add a guardrail**'s change limit, on two new files.

After last month's night of 140 disabled accounts (**Guardrails and risks**) and this morning's bad list (**Add a guardrail**), Tom wants the old job replaced, not patched. Until then leavers are disabled by hand. Sam has copied this morning's exports, cut down to a few people, for you to build the replacement on.

## Example

One step, on different data: a dental practice's roster, `roster.csv` (`id,name,role`), and the ids of its hygienists, each on its own line:

```
$ awk -F, '$3 == "hygienist" {
>   print $1 }' roster.csv
4
12
```

Your prompt and paths will look different.

## Try it

Two files, each with a header line:

- `hr.csv`: the HR system's export of everyone whose record changed in the last week, one person per line: `staff_id,name,status,last_day`. A person has left when their status is exactly `left`. `active` and `leaving` (their last day is still to come) haven't, and nor has a blank status;
- `accounts.csv`: every account still enabled, one per line: `account,staff_id`. The staff id is the owner's, as in `hr.csv`; some people have two accounts, and some none.

Write `leaver.sh` so that `bash leaver.sh HR_EXPORT ACCOUNTS [--apply]`:

1. prints the accounts of everyone who has left, one per line, in sorted order, as `sort` gives them, and nothing else;
2. changes nothing, unless its third argument is `--apply`;
3. with `--apply`, also writes the same list to `disabled.txt`, replacing whatever it held, one account per line, ending with a newline (with nobody to disable, the file may be empty);
4. refuses when more than 5 accounts would go, dry run or not: `refusing: N accounts` to standard error, exit code 2, and `disabled.txt` not created, emptied or changed.

Stretch: an export whose status column is blank, in a few rows or in every row, disables nobody it shouldn't.

The new sentence: under `set -u`, `$3` is an error when there's no third argument, so read an optional argument as `"${3:-}"`, which is empty when it's missing.

**Run** runs a dry run, then `--apply`, on the files here. The check uses other weeks' exports, given as the two arguments. Press **Check** to see which goals are met. Press **Reset** to go back to the starting files.

## Hint

Loop over the leavers' staff ids with `for`, and find each one's accounts with `grep`, matching the comma before the id, the whole id and the end of the line. A leaver with no account makes grep exit 1: remember **Write a drift report**. Count and refuse before printing or writing anything.

## Check

Four goals and a stretch. Every run is a copy of the work folder with `check-data/`'s files given as the two arguments (and no `hr.csv` or `accounts.csv`), with a `wc` that pads its count as a Mac's does.

- **right accounts found:** dry runs on three exports print exactly their lists, sorted, with exit 0: this week's (`imarsh`, `jdean`, `lfarrell`; Ravi Kaur is `leaving`, and ids 123, 130 and 230 belong to people still here), September's (`admmtang`, `hvarga`, `mtang`: Michael Tang has two accounts, and the last leaver, Sofia Ibsen, has none, which stops a script whose grep has no `|| true`) and a week with no leavers (nothing). A status other than `active` or a last day that's set (both pick up `leaving` and the header line), `grep ",$id"` and `grep "$id$"` each get their own message, as do a missing second account, an unsorted list, `$3` under `set -u` and reading `hr.csv` by name.
- **dry run changes nothing:** a dry run with no `disabled.txt` leaves none, and one with last night's leaves it byte for byte. A dry run on September's export must still print every account in its list, so a script that does nothing at all doesn't meet this goal. Writing without `--apply` gets its own message.
- **apply writes the list:** `--apply` replaces last night's `disabled.txt` (which lists `jdean`) with exactly this week's list, and creates September's, one account per line ending with a newline. Appending (`>>`), no final newline and an unsorted file get their own messages.
- **mass change refused:** an export whose three leavers have two accounts each (6) is refused in a dry run and with `--apply`: `refusing: 6 accounts` on standard error, exit 2, and `disabled.txt` absent or unchanged. An export where everyone has left (7 accounts) must say `refusing: 7 accounts`, so a typed-in count fails. Counting people (3) instead of accounts, refusing only with `--apply`, writing before the guardrail, exit 1, a padded count and standard output get their own messages. An export with exactly 5 accounts is written.
- **blank statuses ignored (stretch):** with every status blank, nothing is printed, exit 0, and `--apply` disables nobody (a script that reads a blank as left is refused by its own guardrail here, and fails); with two blank statuses among two leavers, only `imarsh` and `jdean` are printed.

It draws on: **Write a drift report**, **Guardrails and risks** and **Add a guardrail**; the Shell course's awk, grep, cut, sort, for loops and strict mode.
