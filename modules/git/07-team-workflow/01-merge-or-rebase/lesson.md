+++
key = "merge-or-rebase"
work_area = "answer"

[check]
type = "answer"
expected = "6"
match = "number"
hint = "a rebase makes no merge commit: it copies your branch's commits onto the end of main."
+++
# Merge or rebase?

## Concept

When `main` has moved on since you made your branch, there are two ways to bring its new commits into your branch.

- **Merge** makes a new merge commit that joins the two lines. Your commits stay exactly as they were.
- **Rebase** takes your branch's commits and replays them, one by one, on top of the tip of `main`. They become new commits with the same changes and messages. The history is one straight line, with no merge commit.

Because a rebase replaces commits with new ones, only rebase commits nobody else has. If you've already pushed them, a teammate's clone still has the old ones, and the two histories no longer agree. Merge shared work; rebase your own unpushed work.

## Example

`main` has commits A, B and C. Your branch started at A and has X, Y and Z.

You merge `main` into your branch. `git log --oneline` on your branch lists every commit it can reach, on both lines: A, B, C, X, Y, Z and the new merge commit, so **7**.

After a rebase instead, the same branch would read A, B, C, then new copies of X, Y and Z.

## Try it

`main` has commits A, B, C and D. Your branch started at B and has two commits of its own, P and Q.

On your branch you run `git rebase main`. How many commits does `git log --oneline` list on your branch now? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Write the branch out as one line, oldest first, after the rebase. Does it need a merge commit?

## Check

The answer must be 6: A, B, C, D, then the new copies of P and Q, and no merge commit. Likely mistakes: 7 (a merge commit counted), 4 (only `main`), 8 (the old P and Q counted as well as the new ones) and 2.
