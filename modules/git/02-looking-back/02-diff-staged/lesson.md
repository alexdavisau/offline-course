+++
key = "diff-staged"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# What's staged? git diff --staged

## Concept

Plain `git diff` compares your files with the **staging area**, so it shows only changes you haven't staged yet. Once you `git add` a change, it disappears from `git diff`.

To see what **is** staged, what the next commit will hold, compare the staging area with the last commit:

```
$ git diff --staged
```

The output reads exactly like `git diff`: `-` lines out, `+` lines in. (`--cached` is an older name for the same option.)

One file can be in both lists. Stage an edit with `git add`, then keep editing: the first edit is staged, and the newer one isn't. `git status` then lists the file twice, under "Changes to be committed" and "Changes not staged for commit". A commit takes only the staged part.

So `git diff --staged` before you commit answers "what am I about to save?".

## Example

```
$ git diff --staged
diff --git a/rota.md b/rota.md
index 1c2d3e4..9a8b7c6 100644
--- a/rota.md
+++ b/rota.md
@@ -2,2 +2,3 @@
 Monday: Priya
 Tuesday: Sam
+Wednesday: Priya
```

The Wednesday line is staged. Plain `git diff` wouldn't show it. Your IDs will be different. Your prompt and paths will look different.

## Try it

Sam staged one new line in `tomato-soup.md`, then added another line to the file without staging it.

1. Use `git diff --staged` to see which line is staged, and `git diff` to see the other one.
2. Commit **only what's staged**, with a message that names the ingredient it adds (for example "Add ... to the soup").
3. Leave the other line in the file, not committed.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Don't run `git add` this time: the staged line is already staged, and adding the file again would stage the second line too.

## Check

Exactly one new commit after "Add a shopping list". Its `tomato-soup.md` holds `- 1 tsp sugar` and not the basil line, it changes no other file, and its message mentions sugar (any case). The working `tomato-soup.md` still has the basil line.

Mistakes tried: `git add` then commit, and `git commit -a` (basil included); a message naming basil; a message naming neither; the basil line thrown away; no commit.
