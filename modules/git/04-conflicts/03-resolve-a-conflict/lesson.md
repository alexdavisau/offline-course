+++
key = "resolve-a-conflict"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Resolving a conflict

## Concept

To **resolve** a conflict, you edit the file until it says what you want, then tell Git it's done:

1. Open the file in a text editor. Between the markers, write the version you want: one side, the other, or a mix of both.
2. Delete the three marker lines, `<<<<<<<`, `=======` and `>>>>>>>`, so only recipe text is left.
3. Stage the file with `git add`: that marks it resolved.
4. Commit with `git commit -m "…"`. That makes the **merge commit**, with two parents.

Any editor works. `nano` is in most terminals: `nano notes.md` opens the file, **Ctrl+O** then Enter saves, **Ctrl+X** leaves.

Run `git status` at any point: it says what's still unmerged.

## Example

Keeping both sides of the pancake clash from the last lesson. The file's clashing part becomes one line:

```
2. Cook on a very hot pan, then flip.
```

Then:

```
$ git add pancakes.md
$ git commit -m "Merge crispy"
[main 4e1c9a0] Merge crispy
```

Your prompt and paths will look different. Your IDs will be different.

## Try it

The work folder starts where the last lesson stopped: `main` is merging `spicy`, and `tomato-soup.md` has a conflict in its last step.

Sam wants both changes: simmer for 30 minutes, and blend with a chilli. Make the last step one line that says both:

```
3. Simmer for 30 minutes, then blend with a chilli.
```

Remove the markers, keep the rest of the recipe as it is, then stage the file and commit the merge. Run `git log --oneline --graph` to see the two lines of history join.

Press **Check** when you're done. Press **Reset** to start again from the conflict.

## Hint

The markers are whole lines of their own: delete all three, as well as the version of the step you don't keep. `cat tomato-soup.md` before you commit shows whether any are left.

## Check

`main`'s newest commit must be a merge commit (two parents: "Simmer the soup longer" and the tip of `spicy`), the merge must be finished (no `MERGE_HEAD`) and nothing left uncommitted. Its `tomato-soup.md` must have no marker lines, a step line with both `30 minutes` and `chilli`, spicy's `- 1 red chilli` ingredient, and the soup's other lines. Any wording of the step that has both passes, and so does splitting it into two steps; any commit message passes.

Mistakes and their messages: markers left in (still merging, or committed); only one side kept; file fixed but not staged; staged but not committed.
