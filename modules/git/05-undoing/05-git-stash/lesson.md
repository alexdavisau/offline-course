+++
key = "git-stash"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Putting work aside with stash

## Concept

Half-way through an edit, you need to fix something on another branch. But `git switch` refuses while your unfinished changes would be overwritten, and the edit isn't ready to commit.

`git stash` puts your uncommitted changes aside, in Git's **stash**, and cleans your working tree back to the last commit. Now you can switch branches freely.

```
$ git stash
$ git stash list
$ git stash pop
```

- `git stash list` shows what's put aside: `stash@{0}` is the newest.
- `git stash pop` brings the newest back into your files and removes it from the stash.

Pop on the branch where you stashed: the changes go into whatever files you have when you pop.

## Example

```
$ git stash
Saved working directory and index state WIP on scones: 4c1d8e2 Add scones
$ git status
On branch scones
nothing to commit, working tree clean
$ git stash pop
On branch scones
Changes not staged for commit:
	modified:   scones.md
...
Dropped refs/stash@{0} (b9a63f1c0d4e5f6a7b8c9d0e1f2a3b4c5d6e7f80)
```

Your prompt and paths will look different. Your IDs will be different.

## Try it

Sam is on the branch `smoky`, half-way through adding paprika to the soup's ingredients (not committed). Then Sam spots a typo on `main`: the shopping list says `lemmons`.

1. Try `git switch main`: Git refuses, because of the unfinished soup.
2. Put the soup work aside, switch to `main`, fix `lemmons` to `lemons` in `shopping.txt` in a text editor (`nano shopping.txt`, then **Ctrl+O**, Enter and **Ctrl+X**), and commit it.
3. Switch back to `smoky` and bring the soup work back.

The paprika line should be back in `tomato-soup.md`, still uncommitted. Press **Check** when you're done. Press **Reset** to start again.

## Hint

The fix is a normal commit on `main`. `git stash list` should be empty at the end: pop, don't just look.

## Check

`main` must have a new commit after "Shop for the lemon slice" whose only change is `shopping.txt`, now with `lemons` and no `lemmons`. `smoky` must still end at "Make the soup smoky" (the unfinished work wasn't committed), HEAD must be `smoky`, `tomato-soup.md` in the working tree must have the line `- 1 teaspoon smoked paprika`, and the stash must be empty. `git stash apply` followed by `git stash drop` passes too.

Mistakes and their messages: the unfinished work committed on `smoky` to get away; stashed but never popped; popped on `main`; the typo fixed on `smoky` instead of `main`.
