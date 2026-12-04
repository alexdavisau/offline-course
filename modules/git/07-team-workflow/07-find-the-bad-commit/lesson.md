+++
key = "find-the-bad-commit"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["git-tag", "git-bisect"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "culprit tagged"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "tagged"]

[[check.items]]
name = "bisect ended, back on main"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "ended"]

[[check.items]]
name = "history unchanged"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "unchanged"]
+++
# Project: find the bad commit

## Concept

This is the chapter's project. There's no new idea in it: you'll bisect a team's history to find the commit that broke a test, then name that commit with a tag so the team can talk about it.

Twelve commits is a lot to read through, and the message of the bad one won't say "broke the curry". Let `git bisect` do the searching.

## Example

One step of the pattern, in another repository: Git has just finished a bisect.

```
$ git bisect run sh check.sh
...
9a0b3f2e41c7d58b06f2a3e9d1c4b7f8a5e6d203 is the first bad commit
...
```

The ID before "is the first bad commit" is the one to copy, from your own screen: the first 7 characters are enough. Your prompt and paths will look different. Your IDs will be different.

## Try it

Your work folder is Sam's recipe book, now shared with Priya. `test.sh` checks that the curry serves 4 people. It fails now, but it passed at the oldest commit, "Start the recipe book".

1. Bisect to find the first commit where `sh test.sh` fails.
2. Tag that commit `culprit` (either kind of tag).
3. End the bisect, so you're back on `main`.

Don't change any commits: fixing the curry is a job for another day. `git log --oneline` is long here: press `q` to leave the pager.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again.

## Hint

When the bisect ends, Git leaves you on the last commit it tested, which may be a good one, so a plain `git tag culprit` may land on the wrong one. Give the tag the hash Git printed. Tag before `git bisect reset`, or copy the hash first.

## Check

Three named goals. The check works out the culprit itself: it runs each commit's own `test.sh`, oldest first along `main`, in a scratch folder, and takes the first that fails.

- **culprit tagged:** a tag `culprit` (lightweight or annotated) on exactly that commit. A tag on an earlier commit says test.sh still passes there; a tag on a later one says it isn't the first.
- **bisect ended, back on main:** no bisect open, and on branch `main`.
- **history unchanged:** `main` still has its 12 commits, ending in "Credit Priya in the README", and nothing tracked is changed or staged.

It draws on: git tag: naming a commit; and git bisect: finding a bad commit.
