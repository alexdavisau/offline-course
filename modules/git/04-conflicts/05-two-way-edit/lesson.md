+++
key = "two-way-edit"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["why-conflicts", "conflict-markers", "resolve-a-conflict", "merge-abort"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "winter merged into main"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "merged"]
timeout_secs = 5

[[check.items]]
name = "no conflict markers left"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "markers"]
timeout_secs = 5

[[check.items]]
name = "one milk line: warm buttermilk"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "milk"]
timeout_secs = 5

[[check.items]]
name = "bubbles and stewed apple in the method"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "method"]
timeout_secs = 5

[[check.items]]
name = "everything committed"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "committed"]
timeout_secs = 5
+++
# Project: two cooks, one recipe

## Concept

This is the chapter's project. There's no new idea in it: you'll merge a branch whose changes clash with yours in two places, and settle both.

A file can hold more than one conflict. Git marks each clashing part with its own set of markers and merges everything between them, so look through the whole file, not just the first set.

## Example

One step of the pattern, on a different file: a shopping list where one side wrote `oat milk` and the other `milk (2 L)`. Settled as one line that keeps both wishes:

```
oat milk (2 L)
```

## Try it

Sam's recipe book is in the work folder, on `main`. A friend's branch, `winter`, makes the pancakes a winter breakfast and adds a pumpkin curry. Meanwhile `main` changed the pancakes too.

Merge `winter` into `main`, and settle each conflict in `pancakes.md` so both cooks get their way:

- the ingredients have **one** milk line: a cup of buttermilk, warmed;
- the method keeps both changes to the cooking step: wait for the bubbles, and serve with stewed apple (one step or two, your choice).

Keep the rest of the recipe as it is, then finish the merge with a commit. If it goes wrong part-way, stop the merge and start it again.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from before the merge.

## Hint

There are two sets of markers in `pancakes.md`, one in each section. `git status` tells you when nothing is left unmerged.

## Check

Five goals, each checked on its own.

- **winter merged into main:** on `main`, no merge in progress, and `main`'s newest commit has two parents: "Wait for bubbles before flipping" and the tip of `winter` (so `curry.md` arrives too).
- **no conflict markers left:** no marker lines in `pancakes.md`, in the working tree or in the newest commit.
- **one milk line: warm buttermilk:** exactly one line of `pancakes.md` mentions milk, and it has both `buttermilk` and `warm` (any wording: "warmed buttermilk" or "buttermilk, warmed"); the flour and egg lines are still there.
- **bubbles and stewed apple in the method:** the method has `bubbles` and `stewed apple`, in one step or two, and the first step is still there.
- **everything committed:** the merge commit exists and nothing is left uncommitted.

The content goals read the working tree, so they tick off before the commit. It draws on: Why conflicts happen; Reading a conflict; Resolving a conflict; and Stopping a merge.
