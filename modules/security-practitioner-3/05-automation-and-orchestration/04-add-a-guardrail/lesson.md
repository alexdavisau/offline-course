+++
key = "add-a-guardrail"
work_area = "editor"
editable = ["disable.sh", "leavers.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 20

[run]
cmd = ["sh", "-c", "bash disable.sh; echo \"exit code: $?\"; if [ -f disabled.txt ]; then echo '== disabled.txt'; cat disabled.txt; fi"]
+++
# Add a guardrail

## Concept

A **change limit** counts what a script is about to change, and stops before changing anything if the count is too high.

To count a file's lines, read it with `<`, so `wc` prints only the number:

```
n=$(wc -l < list.txt | tr -d ' ')
```

On a Mac, `wc` pads the number with spaces (`       6`). `tr -d ' '` takes them out, so the count is the same everywhere.

Inside `[ ]`, compare numbers with `-gt` (greater than), `-ge` (greater than or equal), `-lt` (less than) or `-eq` (equal): `[ "$n" -gt 5 ]`. Never `>`: inside `[ ]` it's a redirect, which makes a file called `5` and lets the test pass.

Put the check **before** the first line that writes anything: even `> out.txt` on its own creates or empties the file.

## Example

A vet clinic's reminder script texts the pets due for a vaccination. It never sends more than 50 in a night:

```
n=$(wc -l < due.txt | tr -d ' ')
if [ "$n" -gt 50 ]; then
    echo "too many: $n" >&2
    exit 2
fi
```

## Try it

`disable.sh` copies `leavers.txt` (one account per line) to `disabled.txt`, which the directory sync reads at 02:00 to switch those accounts off. This morning's `leavers.txt`, waiting for tonight's sync, holds 8 accounts, four times a normal night's, all of people still at work: the HR export has gone wrong again, and Tom has paused the job.

Edit `disable.sh` so that when `leavers.txt` holds **more than 5** accounts, it:

- prints `refusing: N accounts`, with N the count, to standard error;
- exits with code 2;
- changes nothing: `disabled.txt` isn't created, emptied or changed.

With 5 or fewer it works as before, replacing `disabled.txt`.

**Run** runs it here. The check also runs it on other lists, with a `wc` that pads its count as a Mac's does. Press **Reset** to go back to the starting files.

## Hint

If 5 accounts are refused, look at your comparison: more than 5 isn't 5 or more. If the message has spaces before the number, see the Concept's `tr`.

## Check

The check runs a copy of `disable.sh` with `bash` six times, each with one of `check-data/`'s lists as `leavers.txt`, and with a `wc` first on the PATH that pads its count to 8 places, as macOS's does:

- 3 accounts and 5 accounts, with last night's `disabled.txt` there: exit 0, and `disabled.txt` holds exactly the list;
- an empty list: exit 0, and `disabled.txt` holds no account;
- 6 accounts, no `disabled.txt` yet: exit 2, `refusing: 6 accounts` on standard error, and still no `disabled.txt`;
- 6 accounts, last night's `disabled.txt` there: exit 2, the message, and the file byte for byte as it was;
- 9 accounts: `refusing: 9 accounts`, so a typed-in count fails.

Each likely mistake gets its own message: `-ge 5` (5 refused), `[ "$n" > 5 ]` (a file called `5`, and 3 refused), a padded count in the message (`refusing:        6 accounts`) or one the test can't read, exit 1, the message on standard output, and `disabled.txt` written or emptied before the check.

It draws on: **Guardrails and risks**; the Shell course's wc, command substitution, if and exit codes.
