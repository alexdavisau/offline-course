+++
key = "git-revert"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Undoing a commit with revert

## Concept

`git revert` undoes an older commit by adding a **new** commit that does the opposite: lines it added are removed, lines it removed come back. Commits made after it stay as they are.

```
$ git revert --no-edit HEAD~2
```

Name the commit to undo by its hash from `git log --oneline` (the first few characters are enough), or count back from the newest: `HEAD~1` is the commit before `HEAD`, `HEAD~2` the one before that.

`--no-edit` takes Git's ready-made message, `Revert "…"`. Without it, a text editor opens (vi, or nano on Ubuntu and WSL, or the editor you've set for Git): to accept the message, press Esc, type `:wq` and press Enter in vi, or press **Ctrl+X** in nano.

Nothing is deleted: the mistake and its undoing both stay in the history. That makes revert the safe way to undo a commit others already have.

## Example

```
$ git log --oneline
d41a7e2 Add scones
8b0c915 Use salted butter
...
$ git revert --no-edit 8b0c915
[main 3f9e6c1] Revert "Use salted butter"
 1 file changed, 1 insertion(+), 1 deletion(-)
```

Your prompt and paths will look different. Your IDs will be different.

## Try it

Sam's "Season the soup" commit put a whole cup of salt in the tomato soup. Since then Sam has added a pumpkin curry, which is fine.

Undo "Season the soup" with `git revert`, keeping the curry. Then check: `cat tomato-soup.md` shows no salt, and `git log --oneline` shows both the mistake and the revert.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Find "Season the soup" in `git log --oneline`: it isn't the newest commit, so `HEAD` is the wrong one to name.

## Check

On `main`, with at least one new commit on top of "Add pumpkin curry": "Season the soup" must still be in the history, `curry.md` still in the newest commit, and `tomato-soup.md` in the newest commit exactly as it was before "Season the soup". Nothing may be left uncommitted, and no revert may be in progress. Any message passes. The check reads only the result, so fixing the soup by hand and committing also passes.

Mistakes and their messages: reverting the curry (`HEAD`) instead; `git reset --hard` back past the mistake, which loses the curry; a revert left unfinished.
