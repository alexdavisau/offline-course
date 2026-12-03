+++
key = "conflict-markers"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Reading a conflict

## Concept

When a merge stops, Git prints `CONFLICT` and the file's name, and `git status` lists that file under **Unmerged paths** as `both modified`. Changes that merged cleanly are already staged.

Inside the file, Git writes both versions of each clashing part, between **conflict markers**:

```
<<<<<<< HEAD
the line as your branch has it
=======
the line as the other branch has it
>>>>>>> other-branch
```

`HEAD` is the branch you're on, the one you're merging into. The part after `=======` comes from the branch you named in `git merge`. Some setups add a third part, starting `|||||||`, with the original text: it goes too when you delete the markers. Every other line of the file is already merged.

Nothing is committed yet: the merge is **in progress** until you finish it or stop it.

## Example

Merging a branch `crispy` that changed the same pancake line as `main`:

```
$ git merge crispy
Auto-merging pancakes.md
CONFLICT (content): Merge conflict in pancakes.md
Automatic merge failed; fix conflicts and then commit the result.
$ cat pancakes.md
...
<<<<<<< HEAD
2. Cook on a hot pan, then flip.
=======
2. Cook on a very hot pan.
>>>>>>> crispy
```

Your prompt and paths will look different.

## Try it

Sam's recipe book is in the work folder, on `main`. The branch `spicy` makes the tomato soup hotter, but `main` has changed the soup too.

1. Merge `spicy` into `main`. Git stops with a conflict.
2. Run `git status` to see which file is unmerged.
3. Run `cat tomato-soup.md` and find the markers. Which line did both sides change? Which change merged on its own?

Leave the conflict as it is: the next lesson fixes it. Press **Check**. Press **Reset** to start again.

## Hint

You're already on `main`, so the merge is one command, naming the other branch.

## Check

A merge of `spicy` must be in progress on `main` (`MERGE_HEAD` is the tip of `spicy`). A learner who went further and committed the merge also passes. Fails: no merge started (or one aborted), a merge started from `spicy` instead of `main`, a merge of something other than `spicy`.
