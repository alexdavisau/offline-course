+++
key = "build-the-trip-folder"
revision = 1
work_area = "terminal"
editable = ["head.txt", "items.txt"]
project = true
builds_on = ["what-is-a-path", "redirect", "ls", "cd", "parent-folder", "mkdir", "touch", "cat"]

[check]
type = "criteria"

[[check.items]]
name = "folders built"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" folders"]

[[check.items]]
name = "empty files made"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" empty-files"]

[[check.items]]
name = "packing list assembled"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" packing-list"]

[[check.items]]
name = "index saved"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" index"]

[[check.items]]
name = "nothing in the wrong place"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" tidy"]
+++
# Project: build the trip folder

## Concept

This is the chapter's project. There's no new idea in it. You'll use what this chapter taught, all together, to build a small set of folders and files from a plan.

You're getting ready for a camping trip. Your work folder holds two files: `head.txt`, a heading line, and `items.txt`, the three things to pack. Your job is to make a `trip` folder that holds everything for the trip, laid out exactly as planned.

## Example

One step of the pattern, on different files: joining two files into a new file inside a folder that already exists.

```
$ cat intro.txt body.txt > notes/story.txt
$ ls notes
story.txt
```

Your prompt and paths will look different.

## Try it

Build this in your work folder, using commands from this chapter:

```
trip/
├── notes.txt        an empty file
├── packing/
│   └── list.txt     head.txt's line, then items.txt's lines
└── maps/
    └── route.txt    an empty file
index.txt            next to trip: the names inside trip
```

- Every name is in lower case.
- `head.txt` and `items.txt` stay where they are.
- Make `index.txt` last, so the list is complete.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from just the two files.

## Hint

Make the folders first, from the outside in. You can make a file in a folder you're not in by putting the folder's path in front of its name, so you never have to move. **Show answer** shows `head.txt` and `items.txt`, then every file in the finished folders, marked new.

## Check

Five named goals, each checked on its own. All paths are relative to the work folder, and names are compared case-exactly.

- **folders built:** folders `trip`, `trip/packing` and `trip/maps`.
- **empty files made:** files `trip/notes.txt` and `trip/maps/route.txt`, each empty (spaces or blank lines only also count).
- **packing list assembled:** `trip/packing/list.txt` holds `Packing list for the trip`, `tent`, `torch`, `stove`, in that order (the lines are written into the check, not read from the starter files).
- **index saved:** `index.txt` lists exactly `maps`, `notes.txt` and `packing`, in any order or layout, as `ls` would save them.
- **nothing in the wrong place:** `trip` exists, and holds only `notes.txt`, `packing` and `maps`; `packing` holds only `list.txt` and `maps` only `route.txt`; the work folder holds only `head.txt`, `items.txt`, `trip` and `index.txt`. Names starting with `.` are ignored.

Any order of commands passes, with `cd` and `..` or paths from the work folder, and `mkdir -p` too.

It draws on: What a path is; Saving a command's output to a file; ls: what is in here?; cd: moving into a folder; Going up with ..; mkdir: making a folder; touch: making an empty file; and cat: joining files.
