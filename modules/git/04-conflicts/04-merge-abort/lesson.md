+++
key = "merge-abort"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Stopping a merge

## Concept

Sometimes a conflict isn't yours to settle: you need to ask whoever wrote the other branch, or you merged the wrong branch. You can back out:

```
$ git merge --abort
```

`--abort` stops the merge in progress and puts everything back as it was just before `git merge`: the files, the staging area and the branch. The conflict markers go, and so do the changes that had merged cleanly. Nothing is committed, and the other branch is untouched, so you can merge it again later.

It only works while the merge is in progress. Once you've committed the merge, it's part of the history, and undoing it is a job for **Undoing**.

## Example

```
$ git status
On branch main
You have unmerged paths.
  (fix conflicts and run "git commit")
  (use "git merge --abort" to abort the merge)
...
```

`git status` reminds you of the way out. After `git merge --abort`, it ends `working tree clean`.

Your prompt and paths will look different.

## Try it

The work folder is part-way through a merge: `main` was merging `oat-milk`, and `pancakes.md` has a conflict on its milk line. Sam wants to ask the friend who suggested oat milk first, so the merge should wait.

Stop the merge, so `main` is back to how it was before it started. Run `git status` and `git log --oneline` to see that it is.

Press **Check** when you're done. Press **Reset** to start again from the conflict.

## Hint

Don't fix the file and don't commit: Git can undo the whole merge in one go.

## Check

No merge may be in progress (no `MERGE_HEAD`), HEAD must be `main`, still at "Use buttermilk in pancakes" (not a merge commit, nothing new), and the working tree and staging area clean. `git merge --abort` passes, and so does `git reset --hard`, which leaves the same result.

Mistakes and their messages: merge still in progress (markers left, or the file fixed but the merge not stopped); the conflicted file committed as a merge commit; changes left behind.
