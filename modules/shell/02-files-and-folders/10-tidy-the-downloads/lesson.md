+++
key = "tidy-the-downloads"
revision = 1
work_area = "terminal"
editable = ["downloads/beach.jpg", "downloads/cat.jpg", "downloads/rates.pdf", "downloads/tax.pdf", "downloads/installer.dmg", "downloads/song.mp3"]
project = true
builds_on = ["mkdir", "home-folder", "cp", "mv", "rm", "what-is-a-glob", "globs"]

[check]
type = "criteria"

[[check.items]]
name = "three folders made"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" folders"]

[[check.items]]
name = "pictures moved"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" pictures"]

[[check.items]]
name = "documents moved"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" documents"]

[[check.items]]
name = "song moved"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" song"]

[[check.items]]
name = "installer deleted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" installer"]

[[check.items]]
name = "tax copy kept"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" tax-copy"]

[[check.items]]
name = "nothing loose in downloads"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" tidy"]
+++
# Project: tidy the downloads

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught, all together, to sort out a messy folder.

On your own computer, everything you download lands in one folder, your Downloads folder, and it soon fills up with photos, forms, songs and installers all jumbled together. Here you have a practice copy, `downloads`, inside the work folder. Work only in that copy: don't `cd ~` in this project.

## Example

One step of the pattern, on different files: gathering every screenshot in a `desktop` folder into a `screenshots` folder that already exists.

```
$ cd desktop
$ mv *.png screenshots/
$ ls screenshots
login.png  menu.png
```

Your prompt and paths will look different.

## Try it

Your work folder holds a folder `downloads`, with six files loose inside it. Tidy it, inside `downloads`:

- make three folders: `pictures`, `documents` and `music`;
- move both pictures (the `.jpg` files) into `pictures` with **one** pattern;
- move both documents (the `.pdf` files) into `documents` with one pattern;
- move the song into `music`;
- delete the installer: you won't need it again;
- keep a copy of the tax file, as `documents/tax-copy.pdf`.

When you're done, `downloads` holds only the three folders. Run `ls` with each pattern before you use it, and `pwd` before `rm`: it should end in `downloads`, or in `tidy-the-downloads` (the work folder) if you haven't moved.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from the six loose files.

## Hint

`cd downloads` first, and every name is short. Make the folders before you move anything into them, and make the tax copy from wherever `tax.pdf` is at the time. **Show answer** marks the six starting files deleted from where they started, then lists each file in its new place, marked new.

## Check

Seven named goals, each checked on its own. Paths are inside `downloads`, names are compared case-exactly, and each file's starting line is written into the check, so a moved or copied file is told apart from a new one.

- **three folders made:** folders `pictures`, `documents` and `music`.
- **pictures moved:** `pictures/beach.jpg` and `pictures/cat.jpg`, unchanged.
- **documents moved:** `documents/rates.pdf` and `documents/tax.pdf`, unchanged.
- **song moved:** `music/song.mp3`, unchanged.
- **installer deleted:** no `installer.dmg` anywhere in the work folder, in any capitals.
- **tax copy kept:** `documents/tax-copy.pdf` holds the tax file's line, and `documents/tax.pdf` is there too.
- **nothing loose in downloads:** `downloads` holds only the three folders (names starting with `.` are ignored).

The check sees only the result, not what was typed, so it can't tell one pattern from separate moves. Any order passes: the copy made before or after the move, `cd downloads` or paths from the work folder, `mkdir` with three names or three times.

It draws on: mkdir: making a folder; ~: your home folder; cp: copying a file; mv: moving a file; rm: deleting a file; Patterns: * and ?; and Using a pattern in a command.

The solution lists the six starting files in `.removed`.
