+++
key = "find-the-leaver"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(mtan)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "check each leaver's account status, and be careful with look-alike usernames."
+++
# Find the leaver's account

## Concept

To catch leavers whose access was never removed, compare two lists:

- **HR's leaver list**: who has left, and when.
- **The account list**: every account, whether it's active or disabled, and when it was last used.

For each leaver, find their account and check it's disabled. Watch for two traps:

- **Look-alike names.** Usernames are often built from initials and surnames, so two people can have nearly the same one. Match each account to the right person.
- **Use after leaving.** An account used after its owner's last day may mean someone else is using it, so flag it straight away.

## Example

A school's leaver list says Anna Ross left on 1 June.

| Account | Person | Status | Last sign-in |
|---|---|---|---|
| `aross` | Anna Ross | active | 30 May |
| `arossi` | Alex Rossi (staff) | active | today |

`aross` belongs to the leaver and is still active, so it should be closed. `arossi` belongs to someone who still works there.

## Try it

HR's leaver list:

| Leaver | Last day |
|---|---|
| Sanjay Rao | 30 September |
| Mei Lin Tan | 10 October |
| Owen Price | 24 October |

Larkspur's account list:

| Account | Person | Status | Last sign-in |
|---|---|---|---|
| `srao` | Sanjay Rao | disabled | 30 Sep |
| `mtan` | Mei Lin Tan | active | 21 Oct |
| `mtang` | Michael Tang (staff) | active | today |
| `oprice` | Owen Price | disabled | 24 Oct |
| `jdean` | Jo Dean (staff) | active | today |

Which account should be closed? Type the account name, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the account mtan (also accepted, ignoring capitals: the account mtan, user mtan, It's mtan, and mtan followed by a reason, such as "mtan, she left on 10 October"). mtang fails: Michael Tang still works there. srao and oprice fail: they're already disabled. Also worth noticing: mtan was used on 21 October, after Mei Lin Tan left.
