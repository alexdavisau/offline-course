+++
key = "what-is-umask"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''(?i)((it[’']?s|it is|it gets|mode)\s+)?0?640(\s*[,;(—-].*|\s+(because|since|as)\b.*)?'''
hint = "work one digit at a time: owner, group, others. Each umask digit removes its bits from a 6."
+++
# umask: the default for new files

## Concept

A new file's permissions come from a starting point and your **umask** ("user mask"), a setting every shell has. Type `umask` to see yours.

- New files start from **666** (`rw-` for everyone: no execute, so nothing new can run by accident).
- New folders start from **777** (they need `x` to be entered).
- The umask names the permissions to **take away**, digit by digit, with the same 4, 2, 1 as `chmod`.

It isn't subtraction: the umask **removes bits**. A umask digit of 2 removes write, and 7 removes all three. Removing a bit that isn't there changes nothing, so a 6 (`rw-`) with a umask digit of 1 (`x`) stays 6: there's no `x` to remove.

The usual umask, 022, takes write away from the group and others: new files get 644 (`rw-r--r--`) and new folders 755. A private umask, 077, gives files 600.

## Example

With umask **022**, a new file starts at 666, keeps the owner's 6, and loses write (2) from the other two digits: **644**, or `-rw-r--r--`.

## Try it

With umask **027**, what mode does a new file get? Type three digits, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 640 (a leading 0 is fine): the owner keeps 6, the group loses write (6 to 4), and others lose everything (6 to 0). 750 is what a new folder would get; 640 written as `rw-r-----` isn't accepted, since the question asks for digits.
