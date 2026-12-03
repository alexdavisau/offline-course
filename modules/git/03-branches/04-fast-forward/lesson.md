+++
key = "fast-forward"
work_area = "answer"

[check]
type = "answer"
expected = "7"
match = "number"
hint = "a fast-forward only moves main's name along. Does it add a commit?"
+++
# Merging when nothing else changed: fast-forward

## Concept

**Merging** brings the commits of one branch into another. You switch to the branch that should receive the work, then name the other one:

```
$ git switch main
$ git merge drafts
```

The simplest case: `main` hasn't moved since `drafts` was made. Every commit on `main` is already in `drafts`' history, and `drafts` just has more after them. There's nothing to combine, so Git slides `main`'s name forward to the commit `drafts` points at. That's a **fast-forward**, and it says so: `Fast-forward`.

A fast-forward makes **no new commit**. `main` simply points further along the same chain. Afterwards, `main` and `drafts` point at the same commit.

## Example

`main` has 2 commits. `fix` was made at `main`'s latest commit and has 1 more commit of its own. `main` hasn't changed. On `main`:

```
$ git merge fix
Updating 3f9e2a1..b72c8d4
Fast-forward
 notes.md | 1 +
 1 file changed, 1 insertion(+)
```

`main` now points at `fix`'s commit, so `git log --oneline` on `main` lists **3** commits. Your IDs will be different. Your prompt and paths will look different.

## Try it

`main` has 4 commits. A branch `tidy` was made at `main`'s latest commit and has 3 commits of its own after it. Nobody has committed on `main` since.

On `main`, you run `git merge tidy`. Afterwards, how many commits does `git log --oneline` on `main` list? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Draw the chain: `main`'s commits, then `tidy`'s. Where does `main` point after a fast-forward?

## Check

The answer is 7: `main`'s 4 commits plus `tidy`'s 3, and no merge commit, since it's a fast-forward. 8 (counting a merge commit) and 3 or 4 are the likely mistakes.
