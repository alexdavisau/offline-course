+++
key = "reset-modes"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "Sam commits, then remembers a file that belongs in the same commit. Sam wants the commit undone but its changes still **staged**, ready to add the file and commit again. Which command?"
hint = "which mode leaves the staging area as it was?"

[[check.items.options]]
text = "`git reset --soft HEAD~1`"
correct = true
why = "--soft moves only the branch: the commit's changes stay staged."

[[check.items.options]]
text = "`git reset --mixed HEAD~1`"

[[check.items.options]]
text = "`git reset --hard HEAD~1`"

[[check.items]]
label = "Item 2"
question = "Sam runs `git reset HEAD~1`, with no mode. Where are the undone commit's changes now?"
hint = "with no mode, reset uses its default mode."

[[check.items.options]]
text = "staged, ready to commit"

[[check.items.options]]
text = "in the working tree, but not staged"
correct = true
why = "With no mode, reset is --mixed: the staging area is reset too, but your files keep the changes."

[[check.items.options]]
text = "gone from the working tree and the staging area"

[[check.items]]
label = "Item 3"
question = "Sam has edited `README.md` without staging or committing it, then runs one of these. Which one throws that edit away for good?"
hint = "which mode changes the files in the working tree?"

[[check.items.options]]
text = "`git reset --soft HEAD~1`"

[[check.items.options]]
text = "`git reset HEAD~1`"

[[check.items.options]]
text = "`git reset --hard HEAD~1`"
correct = true
why = "--hard rewrites the working tree to match the commit, and an edit that was never committed can't be got back."
+++
# Three kinds of reset

## Concept

`git reset` moves the branch you're on back to an earlier commit, such as `HEAD~1`, the one before the newest. The commits after it leave the branch. Its **mode** says what happens to their changes:

| Mode | Branch | Staging area | Working tree |
|---|---|---|---|
| `--soft` | moved | kept | kept |
| `--mixed` | moved | reset | kept |
| `--hard` | moved | reset | reset |

- `--soft`: the changes stay staged, ready to commit again.
- `--mixed`, the default when you give no mode: the changes stay in your files, unstaged.
- `--hard`: your files go back to that commit too. Any edit that was never committed is lost.

Unlike revert, reset rewrites history, so use it only on commits nobody else has.

## Example

`main` ends with "Add scones", and the files are clean. Sam runs:

```
$ git reset --hard HEAD~1
HEAD is now at 8b0c915 Use salted butter
$ git status
On branch main
nothing to commit, working tree clean
```

"Add scones" has left `main`, and `scones.md` has gone from the folder.

Your prompt and paths will look different. Your IDs will be different.

## Try it

Pick an answer for each item, then press **Check**. Press **Reset** to clear your picks.

## Hint

Read the table one row at a time: each mode resets one more place than the one above it.

## Check

Three questions. Item 1: keep the changes staged, `--soft`. Item 2: no mode means `--mixed`, so the changes are in the working tree, unstaged (the trap: staged). Item 3: only `--hard` loses an uncommitted edit.
