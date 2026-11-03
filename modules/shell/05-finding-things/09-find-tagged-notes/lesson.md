+++
key = "find-tagged-notes"
revision = 1
work_area = "terminal"
editable = ["setup.sh", "Shared Drive/Ops Notes/2026 Q3/dock 4 outage.md", "Shared Drive/Ops Notes/2026 Q3/dock 4 outage.bak", "Shared Drive/Ops Notes/2026 Q3/scanner swap.md", "Shared Drive/Ops Notes/2026 Q3/roster change.md", "Shared Drive/Ops Notes/2026 Q3/team lunch.md", "Shared Drive/Ops Notes/handover checklist.md", "Shared Drive/Ops Notes/cold room alarm.md", "Shared Drive/Ops Notes/cold room alarm.bak", "Shared Drive/Depot Logs/melbourne.md", "Shared Drive/Depot Logs/sydney.txt", "Shared Drive/Scans/delivery 0412.pdf", "Shared Drive/Scans/delivery 0807.pdf", "Shared Drive/Scans/delivery 1101.pdf", "Shared Drive/Scans/delivery 1102.pdf"]
project = true
builds_on = ["wc", "find-by-name", "find-by-type", "find-by-age", "grep-recursive", "what-is-xargs", "xargs", "spaces-in-names", "print0"]

[check]
type = "criteria"

[[check.items]]
name = "tagged notes listed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" tagged"]

[[check.items]]
name = "tagged notes counted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" count"]

[[check.items]]
name = "backup copies removed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" backups"]

[[check.items]]
name = "old scans listed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" old"]

[[check.items]]
name = "folders listed"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" folders"]
+++
# Project: gather the incident notes

## Concept

This is the chapter's project. There's no new idea in it: you'll find files by name, kind, age and content, and act on them safely, in folders whose names have spaces.

Like the last two projects, it's a job for Tom, this time on Larkspur's shared drive, ahead of an audit.

## Example

One step of the pattern, on a different folder: listing the `.txt` files under `Club Files` that mention `#urgent`, spaces and all.

```
$ find 'Club Files' -name '*.txt' -print0 | xargs -0 grep -l '#urgent'
Club Files/Committee/agm minutes.txt
```

Your prompt and paths will look different.

## Try it

Your work folder holds `Shared Drive/`, with notes, depot logs and scans in folders whose names have spaces. First run `sh setup.sh`, which sets the scans' dates: two old, the rest today. Then, in the work folder:

1. List the `.md` notes that mention `#incident`, one path per line, in `tagged.txt`. Some `.bak` copies mention it too: leave them out.
2. Save how many there are in `count.txt`.
3. Delete every `.bak` file under `Shared Drive`, and keep everything else.
4. List the scans under `Shared Drive` older than 30 days in `old-scans.txt`.

Stretch: list every folder under `Shared Drive` in `folders.txt`.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again (then run `sh setup.sh` again).

## Hint

`grep -rl` would list the `.bak` copies as well. Let `find` choose the `.md` files by name, and hand them to grep through `xargs`, safely.

## Check

Four goals and a stretch, each checked on its own. Paths are compared inside `Shared Drive` (`./` and `Shared Drive/` in front are both fine), in any order; names and lines are written into the check.

- **tagged notes listed:** `tagged.txt` lists exactly the five `.md` notes with `#incident`. The `.bak` copies listed too: "list only the .md notes: find them by name first, then grep -l".
- **tagged notes counted:** the first number in `count.txt` is 5.
- **backup copies removed:** no `.bak` file anywhere, and every other file still holds its starting line.
- **old scans listed:** `old-scans.txt` lists the 2 scans `setup.sh` dates in 2025.
- **folders listed (stretch):** `folders.txt` lists the four folders under `Shared Drive` (`Shared Drive` itself may be listed or not).

It draws on: wc: counting lines, words and bytes; find: searching by name; find -type: files or folders; find -mtime: by age; grep -r: searching inside every file; xargs: lines into arguments; Using xargs; The spaces trap; and find -print0 and xargs -0.
