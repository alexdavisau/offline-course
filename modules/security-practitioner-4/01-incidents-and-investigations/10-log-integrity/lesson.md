+++
key = "log-integrity"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Whoever reached `bkg-02` last month cleared its local logs before leaving. Tom wants the next intruder unable to do that unnoticed, even one with root on the server itself.

What should he set up?"""
hint = "anything kept on bkg-02 can be changed by root on bkg-02. Where must the lines go, and how fast?"

[[check.items.options]]
text = "each line sent at once to a central write-once store"
correct = true
why = "Lines that leave the server as they're written, to storage that can't be changed, are out of the intruder's reach before they can touch them, root or not."

[[check.items.options]]
text = "hourly log rotation, so that each local file stays small"
why = "Rotation keeps files a manageable size. The rotated files are still on the server, where root can delete them."

[[check.items.options]]
text = "encryption at rest for the disk that holds the local logs"
why = "Encryption at rest protects a stolen disk. Root on the running server reads and deletes the logs as freely as before."

[[check.items.options]]
text = "local log retention raised from 30 days to a full year"
why = "Keeping logs longer doesn't stop anyone deleting them: a year of logs can be cleared as fast as a month."

[[check.items]]
label = "Item 2"
question = """`fs-01`'s logs reach the collector every few seconds, day and night. On the night of 21 October the collector holds nothing from it between 02:13 and 03:00; then its lines carry on as normal. Nobody restarted it, and no other server shows a break.

What should Tom make of the 47 minutes?"""
hint = "a server that talks every few seconds went quiet, alone, and came back. What could cause that?"

[[check.items.options]]
text = "little: a file server is often idle at that time of night"
why = "fs-01 sends lines every few seconds, night included, so 47 minutes of nothing isn't idleness."

[[check.items.options]]
text = "a fault on the collector, which is dropping lines overnight"
why = "No other server shows a break, so the collector was receiving fine. The silence came from fs-01."

[[check.items.options]]
text = "that the silence is evidence: logging may have been stopped"
correct = true
why = "A gap in a steady stream is a warning sign in itself: someone may have stopped the logging service, or cleared what it held, while they worked."

[[check.items.options]]
text = "a clock fault: fs-01 stamped those 47 minutes' lines wrongly"
why = "A wrong clock would shift lines elsewhere, not leave a hole with nothing at all. The collector also logs when lines arrive."

[[check.items]]
label = "Item 3"
question = """Rosa expects the leak to reach court next year. She wants to show then that the collector's October logs from `bkg-02` weren't altered after they were collected.

What should Tom do with each day's file?"""
hint = "court is a year away. What lets someone then prove the file is the same bytes as today?"

[[check.items.options]]
text = "encrypt it with a key that only Tom himself holds"
why = "Encryption hides the contents. It doesn't prove they're unchanged, and Tom himself could re-encrypt an edited file."

[[check.items.options]]
text = "record its SHA-256 in the custody log as it's closed"
correct = true
why = "A hash recorded when the file is closed, in a separate record, lets anyone next year hash the file again and show it matches."

[[check.items.options]]
text = "copy it to a second folder on the same collector, too"
why = "Two copies on one machine can be edited together, and nothing shows which, if either, is the original."

[[check.items.options]]
text = "compress it and keep it for seven years on the collector"
why = "Keeping it long is retention. Nothing about compression shows the file wasn't edited first."
+++
# Log integrity

## Concept

An intruder with admin rights on a server can edit or delete the logs kept on it. Logs that matter as evidence need:

- **central collection**: each line sent to a collector as it's written, before an intruder can touch it (**Reading syslog**, part 3);
- **write-once storage**, which nobody can change, admins included;
- a **hash** of each day's file, recorded elsewhere when the file closes, so a later edit shows.

**Gaps** are a warning sign in themselves: a server that logs steadily and goes silent may have had its logging stopped, or cleared.

Three neighbours don't protect integrity: **rotation** manages file size, **encryption at rest** protects a stolen disk, and longer **retention** only keeps logs longer.

## Example

A surf club's booking server forwards every log line to a cloud log service that can't delete or edit them. When its local logs vanish one night, the club's copies are intact, and the hour of silence before shows when the intruder was at work.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Keeping logs out of reach of root on the server |
| 2 | 47 minutes with nothing from fs-01 |
| 3 | Showing a court next year that the logs weren't altered |

Item 1: sending each line at once to a central write-once store is the only right pick. Encryption at rest is the tempting trap: it protects a stolen disk, not a running server. Rotation and retention leave everything on bkg-02.

Item 2: the silence as evidence is the only right pick. A quiet night is the tempting trap, but fs-01 talks every few seconds. The collector worked for every other server; a clock fault moves lines, it doesn't remove them.

Item 3: recording each day's SHA-256 in the custody log is the only right pick. Encryption is the tempting trap: it hides content but proves nothing. A second copy and compression prove nothing either.
