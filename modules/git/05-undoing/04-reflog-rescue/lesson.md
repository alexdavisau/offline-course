+++
key = "reflog-rescue"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Rescuing a commit with the reflog

## Concept

After `git reset --hard`, the commits that left the branch vanish from `git log`. They aren't deleted yet. Git keeps a diary of everywhere `HEAD` has been, the **reflog**, and keeps a commit only the reflog reaches for at least 30 days:

```
$ git reflog
```

Each line is one move, newest first: a hash, a name such as `HEAD@{2}` ("where HEAD was two moves ago"), and what happened, such as `commit: Add jam` or `reset: moving to HEAD~1`.

Find the commit you lost, then move your branch back to it with the reset you already know, giving the hash or the `HEAD@{…}` name:

```
$ git reset --hard HEAD@{3}
```

The branch, the staging area and your files all go back to that commit. Use `git status` first: `--hard` still throws away uncommitted edits.

## Example

```
$ git reflog
5a8c2d0 HEAD@{0}: reset: moving to HEAD~1
e7b41f9 HEAD@{1}: commit: Add jam
5a8c2d0 HEAD@{2}: commit: Add scones
```

The lost "Add jam" commit is `HEAD@{1}`; its hash is on the same line.

Your prompt and paths will look different. Your IDs will be different.

## Try it

Sam committed a pumpkin curry, then ran one `git reset --hard` too many, and the curry vanished: `git log --oneline` no longer shows it, and `curry.md` has gone.

Find "Add pumpkin curry" in the reflog and get it back onto `main`: the commit itself, with `curry.md` back in the folder. Then check with `git log --oneline` and `ls`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Read the reflog's lines for `commit: Add pumpkin curry`, and use the name or hash on that line. Stay on `main`: don't `git checkout` the old commit.

## Check

HEAD must be `main` (not detached), `main` must reach the original "Add pumpkin curry" commit (the oldest `commit: Add pumpkin curry` entry in the reflog, so a copy with the same message fails), and the working tree and staging area must be clean. `git reset --hard` with the hash or `HEAD@{1}`, and `git merge` with either, all pass.

Mistakes and their messages: `git checkout` of the old commit (detached HEAD); the commit put on a new branch instead of `main`; a copy made with `git cherry-pick`, or by restoring `curry.md` and committing it again; `git reset --soft` or `--mixed`, which leave the files behind.
