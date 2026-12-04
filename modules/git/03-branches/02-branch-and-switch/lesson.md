+++
key = "branch-and-switch"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Making and switching branches

## Concept

Three commands:

```
$ git branch
$ git branch drafts
$ git switch drafts
```

- `git branch` on its own lists the branches, with `*` beside the one you're on.
- `git branch drafts` makes a branch called `drafts`, pointing at the commit you're on. You stay where you were.
- `git switch drafts` moves you onto `drafts`: `HEAD` now names it, and your next commit moves it.

`git switch -c drafts` does both at once: it **c**reates the branch and switches to it.

Older guides use `git checkout drafts` to switch, and `git checkout -b drafts` to create and switch. They still work and do the same here.

A branch name can't have spaces; use `-` between words.

## Example

```
$ git switch -c tidy-up
Switched to a new branch 'tidy-up'
$ git branch
  main
* tidy-up
```

Your prompt and paths will look different.

## Try it

Sam wants somewhere to try new soup ideas without touching `main`.

1. Make a branch called `soup-ideas` at the commit you're on.
2. Switch to it.
3. Run `git branch` to see that you're on it.

Don't commit anything yet. Press **Check** when you're done. Press **Reset** to start again.

## Hint

Making a branch doesn't move you onto it. If `git branch` still stars `main`, you haven't switched.

## Check

A branch `soup-ideas` exists and points at the same commit as `main`; `HEAD` is on `soup-ideas`; `main` is still the setup's last commit ("Add a shopping list").

Mistakes tried: the branch made but not switched to; a differently named branch (`soup_ideas`); a commit made on the new branch.
