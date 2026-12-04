+++
key = "git-diff"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# What changed? git diff

## Concept

`git status` tells you **which** files changed. `git diff` shows **what** changed in them: every line you've edited since the last commit that isn't staged yet.

```
$ git diff
```

For each changed file it prints a header naming the file, then the changed lines with a little context around them:

- a line starting `-` was taken out;
- a line starting `+` was put in;
- a line starting with a space is unchanged context;
- a line such as `@@ -5,3 +5,4 @@` says where in the file the change is.

An edited line shows as both: the old version with `-`, the new one with `+`.

Give a file name to see one file only: `git diff notes.md`.

When the output is longer than the screen, Git shows it a page at a time: Space for more, `q` to leave.

## Example

```
$ git diff
diff --git a/rota.md b/rota.md
index 1c2d3e4..5f6a7b8 100644
--- a/rota.md
+++ b/rota.md
@@ -1,3 +1,3 @@
 # Rota
 Monday: Priya
-Tuesday: Sam
+Tuesday: Priya
```

One line changed in `rota.md`: Tuesday was Sam's and is now Priya's. Your IDs will be different. Your prompt and paths will look different.

## Try it

Sam edited two recipes and can't remember what. One edit adds a new ingredient line, which is good. The other changes an amount by mistake, a typo.

1. Run `git diff` and read both changes.
2. Stage and commit **only** the file with the good change, with any message.
3. Leave the typo where it is, not committed. A later lesson shows how to throw it away.

Press **Check** when you're done. Press **Reset** to start again from the two edits.

## Hint

The file names are in the `+++` lines. Look for the file where a whole new line starts with `+` and no `-` line goes with it.

## Check

Exactly one new commit after the setup's last commit (found by its message, "Add a shopping list"). It must change `tomato-soup.md`, holding the line `- 1 pinch of salt`, and nothing else: not `pancakes.md` (the typo, 10 cups of milk) and no other file.

Mistakes tried and their messages: committing both files (`git add .`); committing only `pancakes.md`; two commits; no commit.
