+++
key = "git-rebase"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git rebase: replaying your work

## Concept

`git rebase <branch>` replays the commits of the branch you're on onto the tip of `<branch>`: put a branch name in place of `<branch>`. So, to move your branch `topic` onto the latest `main`:

```
$ git switch topic
$ git rebase main
```

Git works out which commits are only on `topic`, sets `topic` to the tip of `main`, and makes each of those commits again on top, oldest first. `main` itself doesn't change.

If a replayed commit conflicts, the rebase stops part-way. Fix the file as you would in a merge, `git add` it, then `git rebase --continue`. `git rebase --abort` gives up and puts the branch back as it was.

`git log --oneline --graph --all` draws the branches, so you can see the fork before and the straight line after.

## Example

```
$ git switch notes
$ git rebase main
Successfully rebased and updated refs/heads/notes.
$ git log --oneline
c7d1e44 Add the agenda
9a0b3f2 Add the minutes
b2e5f90 Add the club rules
3f9e2a1 Start the club notes
```

Your prompt and paths will look different. Your IDs will be different.

## Try it

Your work folder is Sam's recipe book. The `desserts` branch, with two lemon slice commits, was made before `main` gained the curry. You're on `main`.

1. Look at the fork with `git log --oneline --graph --all`.
2. Rebase `desserts` onto `main`, with no merge commit.
3. Look again: one straight line, with the lemon slice after the curry.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The rebase replays the branch you're **on**. If you rebase while on `main`, it's `main` that moves.

## Check

`main` must be unchanged (three commits, ending in "Add curry", no lemon slice), no rebase in progress, `main` an ancestor of `desserts`, no merge commit in `main..desserts`, and those commits exactly "Add lemon slice" then "Add the lemon slice method". `desserts` must hold `curry.md` and the whole lemon slice. `git switch` or `git checkout`, and `git rebase main desserts` from `main`, all pass.

Mistakes and their messages: `git merge main` on `desserts` ("a merge commit"); `git rebase desserts` while on `main` ("main has changed"); a correct rebase followed by merging `desserts` into `main` ("main has moved forward"); nothing done ("doesn't start from the tip of main").
