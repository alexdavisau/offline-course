+++
key = "tracking-branches"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Tracking branches

## Concept

`origin/main` is a **remote-tracking branch**: your clone's record of where `main` was on `origin` when you last fetched or pushed. You don't commit on it; fetching moves it.

A local branch can **track** a remote branch, called its **upstream**. Then `git status` compares the two ("Your branch is ahead of 'origin/main' by 1 commit"), and a plain `git push` or `git pull` knows where to go. `git clone` sets `main` to track `origin/main`.

A branch you made yourself tracks nothing, and the remote doesn't have it. To send it and make it track in one go, push with `-u` (short for `--set-upstream`):

```
$ git push -u origin <branch>
```

Put your branch name in place of `<branch>`.

`git branch -vv` shows each branch's upstream in square brackets.

## Example

```
$ git push -u origin soups
To /home/sam/work/club.git
 * [new branch]      soups -> soups
branch 'soups' set up to track 'origin/soups'.
$ git branch -vv
  main  8c41d07 [origin/main] Add the plan
* soups e61f0a3 [origin/soups] Add pumpkin soup
```

Older Git words the third line as "Branch 'soups' set up to track remote branch 'soups' from 'origin'." Your prompt and paths will look different. Your IDs will be different.

## Try it

In `recipes`, Sam has a branch `desserts` with a lemon slice recipe on it. Only Sam's clone has it so far: `shared.git` doesn't.

1. `cd recipes`, and run `git branch -vv`: `desserts` has no upstream.
2. Push `desserts` to `shared.git` so that it tracks `origin/desserts`, with one command.
3. Run `git branch -vv` again to see the upstream.

You don't need to switch branches first. Press **Check** when you're done. Press **Reset** to start again.

## Hint

A plain `git push origin desserts` sends the branch but doesn't set the upstream. If you've done that already, push it again with `-u`.

## Check

`shared.git` must have a branch `desserts` at the same commit as `desserts` in `recipes`, `recipes` must have `branch.desserts.remote = origin` and `branch.desserts.merge = refs/heads/desserts`, and `shared.git`'s `main` must not hold the lemon slice. Passes: `git push -u origin desserts`, `git push --set-upstream origin desserts`, `git switch desserts` then `git push -u origin HEAD`, or a push followed by `git branch -u origin/desserts desserts`.

Mistakes and their messages: pushed without `-u` ("doesn't track origin/desserts yet"); `git push -u origin main` while on `main` ("no desserts branch yet"); `git push origin desserts:main` (the lemon slice in `main`).
