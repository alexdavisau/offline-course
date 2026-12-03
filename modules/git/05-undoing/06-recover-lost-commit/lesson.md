+++
key = "recover-lost-commit"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["reset-modes", "reflog-rescue", "git-stash"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "lost commits back on main"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "back"]
timeout_secs = 5

[[check.items]]
name = "main ends where it did before the accident"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "tip"]
timeout_secs = 5

[[check.items]]
name = "README work kept, uncommitted"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "readme"]
timeout_secs = 5

[[check.items]]
name = "nothing left in the stash"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "stash"]
timeout_secs = 5
+++
# Project: the lost curry

## Concept

This is the chapter's project. There's no new idea in it: you'll rescue lost commits without losing the work you're in the middle of.

Two things to keep in mind. The reflog's `HEAD@{…}` names count moves, so they shift every time `HEAD` moves (a `git stash` counts as one): read `git reflog` again just before you use a name, or use the hash, which never changes. And `git reset --hard` throws away uncommitted edits, so put them somewhere safe first.

## Example

One step of the pattern, on different work. Sam lost an "Add jam" commit, then ran `git stash`:

```
$ git reflog -3
5a8c2d0 HEAD@{0}: reset: moving to HEAD
5a8c2d0 HEAD@{1}: reset: moving to HEAD~1
e7b41f9 HEAD@{2}: commit: Add jam
```

Before the stash, "Add jam" was `HEAD@{1}`. The stash cleaned the files with a reset of its own, which moved every name on by one, so now it's `HEAD@{2}`. Its hash stayed the same.

Your prompt and paths will look different. Your IDs will be different.

## Try it

Sam added a pumpkin curry and its shopping, two commits, then ran `git reset --hard HEAD~2` by accident. Both commits have vanished from `main`.

Sam is also in the middle of an edit to `README.md`, a list of recipes still to try, which isn't ready to commit.

Get both lost commits back onto `main`, the originals from the reflog, so `main` ends exactly where it did before the accident. Keep the README edit, still uncommitted, and leave nothing behind in the stash.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from just after the accident.

## Hint

`git status` first: the README edit is exactly what `--hard` would throw away. The newer of the two lost commits is "Add curry to the shopping list".

## Check

Four goals, each checked on its own.

- **lost commits back on main:** HEAD is `main` (not detached), and `main` reaches the original "Add pumpkin curry" and "Add curry to the shopping list" commits: each the oldest `commit: <message>` entry in the reflog, so a cherry-picked or hand-made copy with the same message fails.
- **main ends where it did before the accident:** `main`'s newest commit is the original "Add curry to the shopping list", and nothing else is staged or changed except `README.md`.
- **README work kept, uncommitted:** `README.md` in the working tree has the line "Still to try: laksa, dumplings.", and the newest commit's `README.md` doesn't.
- **nothing left in the stash:** `git stash list` is empty.

Right answers: stash, reset `--hard` to the newer lost commit, pop; or `git merge` with the newer lost commit's hash (a fast-forward, which leaves the README edit alone). It draws on: Three kinds of reset; Rescuing a commit with the reflog; and Putting work aside with stash.
