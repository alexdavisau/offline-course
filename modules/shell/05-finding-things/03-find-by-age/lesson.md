+++
key = "find-by-age"
revision = 1
work_area = "terminal"
editable = ["setup.sh", "scans/dock-0314.pdf", "scans/dock-0602.pdf", "scans/manifest-1101.pdf", "scans/manifest-1102.pdf", "scans/pod-0911.pdf", "scans/pod-1102.pdf"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# find -mtime: by age

## Concept

Every file remembers when it was last changed. `-mtime` ("modified time") picks files by that age, counted in **whole days**:

- `-mtime +30` means **more than** 30 whole days ago, so 31 days or older;
- `-mtime -7` means less than 7 days ago: changed this week.

The `+` or `-` matters: without it, `-mtime 30` means exactly 30 whole days, which is rarely what you want.

```
$ find photos -type f -mtime +365
```

lists the photos untouched for more than a year.

## Example

```
$ find receipts -type f -mtime +90
receipts/march-fuel.pdf
receipts/april-tyres.pdf
```

Your prompt and paths will look different.

## Try it

Your work folder holds `scans/`, Larkspur's scanned delivery papers. Their dates are whatever the copy gave them, so first run:

```
$ sh setup.sh
```

`setup.sh` sets the scans' dates: three old, the rest today. It uses `touch -t` for the old ones (`touch` with `-t` sets a file's date instead of making a file), and plain `touch` on an existing file sets its date to now.

Then save the path of every scan **older than 30 days** in a new file, `old.txt`.

Press **Check** when you're done. Press **Reset** to start again (then run `sh setup.sh` again).

## Hint

Older than means more than, so the number needs a sign in front of it.

## Check

`old.txt` must list exactly the 3 scans `setup.sh` dates in 2020 and 2025 (written into the check; the dates are fixed, so the answer never drifts), in any order.

Mistakes and their messages: empty (`setup.sh` not run, or `-mtime -30`); every scan listed (no `-mtime`, or `setup.sh` not run on an old copy); the wrong scans.
