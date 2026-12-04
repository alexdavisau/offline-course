+++
key = "interactive-rebase"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Interactive rebase: tidying commits

## Concept

`git rebase -i` (interactive) first lists the commits it will replay in an editor, oldest first:

```
pick 3f9e2a1 Add rules
pick 8c41d07 Fix spelling in rules
```

`HEAD~2` means "two commits back from where you are", so `git rebase -i HEAD~2` lists the last two. Change the word at the start of a line to choose what happens to that commit:

- `pick`: keep it as it is;
- `reword`: keep it, but edit its message;
- `squash` (`s`): fold it into the commit above, joining both messages;
- `fixup` (`f`): fold it into the commit above, keeping only that one's message;
- `drop`: throw the commit and its change away.

Save and close, and Git replays the list. Git's editor is vi, or nano on Ubuntu and WSL, or the editor you've set for Git; `GIT_EDITOR=nano` in front picks nano.

## Example

Folding a fix into the commit before it, in nano:

```
$ GIT_EDITOR=nano git rebase -i HEAD~2
```

In nano, change the second line's `pick` to `fixup`, press **Ctrl+O** then **Enter** to save, and **Ctrl+X** to close.

```
Successfully rebased and updated refs/heads/main.
$ git log --oneline
b2e5f90 Add rules
3f9e2a1 Start the club notes
```

Your prompt and paths will look different. Your IDs will be different.

## Try it

Your work folder is Sam's recipe book. The curry went in as three commits: "Add curry", "Fix typo in curry" and "Add rice to curry". Fold them into one commit, "Add curry", that holds the finished recipe.

1. Run `git log --oneline` to see the three.
2. Run this, change the right words, save and close:

   ```
   GIT_EDITOR=nano git rebase -i HEAD~3
   ```

3. Run `git log --oneline` and `cat curry.md` to see the result.

If nano isn't installed, use `GIT_EDITOR=vi`: move to a `pick`, type `cw` then `f` and `Esc` to change it, and `:wq` then Enter to save and close. `GIT_EDITOR=nvim` works too if you did the **Vim** course. Press **Check** when you're done. Press **Reset** to start again.

## Hint

Leave the first line as `pick`: the other two fold into it. `drop` would throw away the typo fix and the rice.

## Check

No rebase in progress, on `main`. The first three commits ("Start the recipe book", "Add pancakes", "Add tomato soup") must be unchanged and hold no `curry.md`, then exactly one more commit, "Add curry", changing only `curry.md`, whose text is the finished recipe (written into the check). `fixup`, `squash` keeping "Add curry" as the first line, and `git reset --soft HEAD~3` then a commit all pass: the check reads only the history.

Mistakes and their messages: only one of the two folded ("still 2 curry commits"); the fixes dropped (curry.md isn't the finished recipe); `HEAD~4`, folding the curry into the tomato soup ("commits before the curry have changed"); the message changed.
