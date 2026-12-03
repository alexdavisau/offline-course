+++
key = "clean-history"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["git-diff", "diff-staged", "git-restore", "restore-staged", "gitignore"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "junk ignored"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "ignored"]
timeout_secs = 10

[[check.items]]
name = "no junk in the history"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "no-junk"]
timeout_secs = 10

[[check.items]]
name = "curry recipe committed"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "curry"]
timeout_secs = 10

[[check.items]]
name = "pancake step committed"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "pancakes"]
timeout_secs = 10

[[check.items]]
name = "soup typo thrown away"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "soup"]
timeout_secs = 10

[[check.items]]
name = "nothing left over"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "tidy"]
timeout_secs = 10
+++
# Project: a clean history

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught, together, to sort a messy folder into tidy commits.

Before you commit, look. Read each change, decide whether it belongs, and only then stage and commit.

## Example

One step of the pattern, in a different project: a wrongly staged log file, unstaged and then ignored.

```
$ git status --short
A  debug.log
$ git restore --staged debug.log
$ git status --short
?? debug.log
$ nano .gitignore
$ git status --short
?? .gitignore
```

`A` in the first column means a new file, staged. Unstaged, it's untracked (`??`), so the `*.log` line now written in `.gitignore` can hide it. Your prompt and paths will look different.

## Try it

This is a fresh copy of the recipe book, where a new curry recipe has just arrived. It's a mess. `git status` lists all of it, and the diffs show what changed inside the files Git already tracks:

- a new recipe, `curry.md`, ready to commit as it is;
- a new step in `pancakes.md`, ready to commit;
- a change to `tomato-soup.md` that's a typo, to throw away;
- junk that must never be committed: `notes.tmp`, `.DS_Store` and the `photos/` folder. Sam already staged `photos/` by mistake.

Leave the recipe book so that the good changes are committed (in one commit or several, with any messages), the typo is gone, the junk is ignored by a committed `.gitignore` and still on disk, and `git status` says there's nothing to commit.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from the mess.

## Hint

`.gitignore` can't hide a file that's already staged. Unstage `photos/` first, or it goes into your commit anyway.

## Check

Six goals, each checked on its own. The setup's last commit is found by its message ("Add a shopping list"), and the expected texts are written in the check.

- **junk ignored:** `.gitignore` is committed; `notes.tmp`, `.DS_Store` and both photos are still on disk and match it (`git check-ignore --no-index`); `curry.md` and `desserts/lemon-slice.md` don't.
- **no junk in the history:** none of the junk is staged or tracked, and no new commit changed it.
- **curry recipe committed:** `curry.md` in `HEAD` is exactly the setup's text.
- **pancake step committed:** `HEAD`'s `pancakes.md` has `3. Serve with lemon and sugar.`
- **soup typo thrown away:** `tomato-soup.md` in `HEAD` and on disk is the setup's committed version.
- **nothing left over:** `git status --porcelain` prints nothing.

It draws on: What changed? git diff; What's staged? git diff --staged; Throwing away a change: git restore; Unstaging a file: git restore --staged; and Ignoring junk: .gitignore.
