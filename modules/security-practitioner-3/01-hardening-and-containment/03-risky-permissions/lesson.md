+++
key = "risky-permissions"
work_area = "terminal"
editable = ["listing.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Find risky permissions

## Concept

If a scheduled job runs a script that anyone can write, it runs whatever an attacker writes in. So reviews look for files whose mode string (the Shell course's **Permissions and environment**) has `w` for others, in **place nine**:

```
- r w x r w x r w x
1 2 3 4 5 6 7 8 9 10
```

Only regular files (`-` in place one) count here:

- a folder (`d`) has its own review: some, like `/tmp` (sticky, `t`), are meant to be shared;
- on Linux, a symbolic link (`l`) always shows `lrwxrwxrwx`, and its own mode is never used, so leave links out.

Anchored with `^`, the count starts at place one, so a `w` in an owner's name can't count. Names here have no spaces, so `awk '{print $NF}'` prints each. On a live server, `find -perm` does this.

## Example

A library's server, its regular files owned by `guest`, the third field (this listing leaves out the date columns, to fit):

```
$ cat lib.txt
total 12
-rw-r--r-- 1 guest staff 120 notes.txt
-rw-r--r-- 1 ada   staff  88 hours.txt
drwxr-xr-x 2 guest staff  64 scans
$ grep -E '^-' lib.txt > f.txt
$ awk '$3 == "guest" {print $NF}' f.txt
notes.txt
```

The folder `scans` belongs to `guest` too, but `^-` leaves it out. Your prompt and paths will look different.

## Try it

`listing.txt` is a saved `ls -l` of `/srv/booking` on one of booking's three cloud servers, about 30 lines.

1. Save your pattern, for `grep -E`, on one line in `pattern.txt`, to find the regular files that others can write. The check tries it on other listings too.
2. Save the names of those files, one per line, in `world-writable.txt`.

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

Count the places from the left, starting at 1 for the type character: others' write is the ninth. If a folder or a link turns up, look at what your pattern says about place one.

## Check

Two things are checked. `pattern.txt` must hold one line, a pattern for `grep -E`. The check tries it on probe lines and on another server's listing the learner never sees (`check-data/listing.txt`, `/srv/tracking`: other names, two files others can write, one of them `-rwxr-xrwx`), so a list of this listing's names fails. It must match `-rw-rw-rw-`, `-rwxrwxrwx`, `-rw-r---w-` (only others can write) and a mode with an ACL's `+`, and must not match an o+w folder (`drwxrwxrwx`), a sticky folder (`drwxrwxrwt`), a link (`lrwxrwxrwx`), group-writable files (`-rw-rw-r--`, `-rwxrwxr-x`), others' execute (`-rw-r--r-x`), a `www-data` owner (a pattern without `^` matches its `w`) or the `total` line. Quotes round the pattern, `\d`, `\w` or `\s`, and an unreadable pattern fail with their own messages.

`world-writable.txt` must list the three planted files, `nightly-export.sh` (`-rwxrwxrwx`), `rates.conf` (`-rw-rw-rw-`) and `upload-notes.txt` (`-rw-r---w-`), in any order, each once. A folder (`uploads`, `tmp`), a link or its target (`current`, `logs`, `releases/2026-11-01`, `/var/log/booking`), a group-writable file (`booking.conf`, `deploy.sh`, `slots.db`, `workers.conf`), whole lines, a repeated name and a missing file each fail with their own message.

It draws on: the Shell course's reading `ls -l`, `grep` anchors and `awk` fields, and the Regex course's counted repetition.
