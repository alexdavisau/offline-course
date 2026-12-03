+++
key = "git-show"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# One commit up close: git show

## Concept

`git log` lists commits. `git show` opens one: who made it, when, its message, and then its changes, written as a diff.

```
$ git show
```

On its own it shows the latest commit. Git calls that commit `HEAD`.

To name an older commit, use either:

- its **ID**, the code at the start of each line of `git log --oneline` (one line per commit). Type the first seven characters: `git show` and the code;
- a position: `HEAD~1` is the commit before `HEAD`, `HEAD~2` the one before that, and so on.

The diff part reads like `git diff`: `-` lines were taken out by that commit, `+` lines put in. Press `q` if it opens a page at a time.

## Example

```
$ git show HEAD~1
Author: Sam Learner <sam@example.com>
Date:   Mon Mar 2 13:00:00 2026 +1100

    Swap Tuesday and Wednesday

diff --git a/rota.md b/rota.md
--- a/rota.md
+++ b/rota.md
@@ -2,3 +2,3 @@
 Monday: Priya
-Tuesday: Sam
-Wednesday: Priya
+Tuesday: Priya
+Wednesday: Sam
```

The real output starts with a `commit` line and the commit's full ID, and has an `index` line after the `diff --git` line; both are left out here. Your prompt and paths will look different.

## Try it

The commit "Tidy the recipes" cleaned up both recipes, and dropped one of the soup's ingredients by accident.

1. Find "Tidy the recipes" with `git log --oneline`, and open it with `git show`.
2. Find the ingredient line it took out of `tomato-soup.md`.
3. Put that exact line back under the soup's other ingredients. It goes in the middle of the file, not at the end, so `>>` can't do it: use a text editor, such as `nano tomato-soup.md`. nano opens the file; **Ctrl+O** then Enter saves, **Ctrl+X** quits. On a Mac, `nano` may open pico, which uses the same keys.
4. Commit the fix, with any message.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The commit changes many lines just to tidy them: those show as a `-` line and a matching `+` line. You're looking for a `-` line in `tomato-soup.md` with no `+` partner.

## Check

At least one new commit after "Add butter to the shopping list". In the latest commit, `tomato-soup.md` holds the line `- 1 tsp smoked paprika` exactly (trailing spaces allowed), anywhere in the file, and still has every line it had before. A line mentioning paprika in another form gets its own message; the line back in the file but not committed gets another.

Mistakes tried: no commit; the line fixed but not committed; `- smoked paprika` (not the exact line); the file replaced by the paprika line alone.
