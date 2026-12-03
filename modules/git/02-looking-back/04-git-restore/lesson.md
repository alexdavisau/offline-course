+++
key = "git-restore"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Throwing away a change: git restore

## Concept

Sometimes an edit is simply wrong, and you want the file back as it was. `git restore` does that:

```
$ git restore notes.md
```

It puts back the version of `notes.md` in the staging area, which is the last committed version unless you've staged something since. Every change you haven't staged is gone.

**Gone means gone.** Those edits were never committed, so Git has no copy of them and can't bring them back. Look at the change with `git diff` first, and name only the files you mean.

You can name several files, or `.` for every file in the folder. `git restore .` throws away **all** your unstaged changes at once, the good ones too.

## Example

```
$ git status --short
 M rota.md
$ git restore rota.md
$ git status --short
$
```

`git status --short` prints one line per changed file; `M` means modified. After the restore, `rota.md` matches its last commit, so there's nothing left to list. Your prompt and paths will look different.

## Try it

Something landed on the keyboard while `pancakes.md` was open, and the file is now a mess. There's also a good, unfinished change in `tomato-soup.md`.

1. Look at both changes with `git diff`.
2. Throw away the change to `pancakes.md` only.
3. Keep the change to `tomato-soup.md` as it is, and don't commit anything.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Name the one file to restore. A `.` would take the soup change with it.

## Check

`HEAD` is still the setup's last commit ("Add a shopping list"), `pancakes.md` has no staged or unstaged changes, and the working `tomato-soup.md` still has the line `- 1 pinch of salt`.

Mistakes tried: `git restore .` (the soup change lost); restoring `tomato-soup.md` instead; doing nothing; committing the mess.
