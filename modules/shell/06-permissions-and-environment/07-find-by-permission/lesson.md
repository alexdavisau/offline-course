+++
key = "find-by-permission"
revision = 1
work_area = "terminal"
editable = ["setup.sh", "site/index.html", "site/track.html", "site/robots.txt", "site/css/main.css", "site/js/track.js", "site/uploads/manifest-1102.csv", "site/config/site.ini"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# find -perm: hunting bad permissions

## Concept

A file that **others** may write is called **world-writable**: anyone who can log in could change it. On a web server that's how a page gets defaced, so admins hunt for them.

`find` picks files by permission with `-perm`. With a minus in front of the mode, it means "**at least** these bits are set", whatever the rest are:

```
$ find shared -type f -perm -0002
```

`0002` is others' write (the last digit, 2); the leading `0` is the special-bits digit from the last lesson, here none. So this lists every file under `shared` that others may write, whatever else it allows.

Searching places you don't own makes `find` complain "Permission denied" about folders it can't open. Add `2>/dev/null` at the end to throw those complaints away, as in **Reading and redirecting**.

## Example

```
$ find photos -type f -perm -0002
photos/2026/sports-day.jpg
```

Your prompt and paths will look different.

## Try it

Your work folder holds `site/`, a copy of Larkspur's tracking website. First run:

```
$ sh setup.sh
```

`setup.sh` makes three of its files world-writable, as a careless upload might.

Then save the path of every world-writable file under `site` in a new file, `world-writable.txt`.

Press **Check** when you're done. Press **Reset** to start again (then run `sh setup.sh` again).

## Hint

The minus in front of the mode matters: without it, `find` looks for files whose mode is exactly that number.

## Check

`world-writable.txt` must list exactly the 3 files `setup.sh` opens up (written into the check), in any order, with or without `./` in front.

Mistakes and their messages: empty with `setup.sh` not run ("run sh setup.sh first"); empty after `setup.sh` (`-perm 0002` without the minus); every file listed (no `-perm`); every file showing `-rwxrwxrwx` (the Windows steps in **chmod: changing permissions**).
