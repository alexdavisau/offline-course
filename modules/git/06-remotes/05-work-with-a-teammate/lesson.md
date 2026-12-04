+++
key = "work-with-a-teammate"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["what-is-a-remote", "git-clone", "fetch-pull-push", "tracking-branches"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "Priya's curry in your main"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "priya"]

[[check.items]]
name = "your pancake change kept"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "mine"]

[[check.items]]
name = "shared.git holds both"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "pushed"]

[[check.items]]
name = "nothing left half-done"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "finished"]
+++
# Project: work with a teammate

## Concept

This is the chapter's project. There's no new idea in it: you'll fetch, merge and push to share work with a teammate, as a real team does every day.

When you and a teammate both commit after your last pull, your `main` and `origin/main` have gone separate ways. Bring her work in with a merge, as you did in **Branches**, then push: the push now holds both lines of work, so nothing of hers is overwritten.

## Example

One step of the pattern, in a different clone: fetching to see what's new on the remote before doing anything else.

```
$ git fetch
$ git status
Your branch and 'origin/main' have diverged,
and have 1 and 2 different commits each, respectively.
```

Your prompt and paths will look different.

## Try it

In `recipes`, Sam has committed a change to the pancakes ("Serve pancakes with lemon") but hasn't pushed it. Since Sam cloned, Priya has pushed a curry recipe to `shared.git`.

Share the work, so that both commits end up in `recipes` and in `shared.git`:

- bring Priya's commit into your `main`, keeping yours;
- push the result to `shared.git`;
- leave no merge half-done and nothing uncommitted.

Never force a push here: it would throw Priya's work away.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again.

## Hint

Try `git push` first and read why it's refused. `git pull` may stop and ask how to combine the two lines of work: `git pull --no-rebase --no-edit` tells it to merge and keep Git's own message; or `git fetch`, then `git merge --no-edit origin/main`, does the same in two steps you know. On older Git (before 2.33) a plain `git pull` merges straight away and opens an editor for the merge message: leave it as it is and close the editor (in vi, press `Esc`, type `:wq`, Enter; in nano, **Ctrl+X**). `git log --oneline --all` shows where everything is.

## Check

Four named goals, all about `recipes` and `shared.git`:

- **Priya's curry in your main:** `main` holds a commit by priya@example.com, and `curry.md`.
- **your pancake change kept:** `pancakes.md` in `main` still has "Serve with lemon".
- **shared.git holds both:** `shared.git`'s `main` is the same commit as `recipes`'s `main`, and still holds Priya's commit (a force push that dropped it fails here).
- **nothing left half-done:** no merge or rebase in progress, nothing staged or changed, on `main`.

A merge (`git fetch` then `git merge --no-edit origin/main`, `git pull --no-rebase --no-edit`, or a plain `git pull` on older Git) and a rebase (`git pull --rebase`, for a learner whose own settings make `git pull` rebase) both pass.

It draws on: What a remote is; git clone: your own copy; fetch, pull and push; and Tracking branches.
