+++
key = "commit-on-a-branch"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Committing on a branch

## Concept

Commit on a branch exactly as on `main`: `git add`, then `git commit -m "…"`. The commit moves only the branch you're on.

Switching branches changes the files in your folder. `git switch` makes them match the commit the branch points at, so a file you changed on one branch looks unchanged on another. Nothing is lost: each version is in its own branch's commits, and switching back brings it back.

That's only true of **committed** work. A change you haven't committed isn't on any branch yet. Git carries it along when you switch, so it turns up on the other branch too, unless that would overwrite a different version there; then Git refuses to switch. Commit before you switch.

`git log --oneline main` shows a branch's commits without switching to it.

## Example

```
$ git switch tidy-up
$ nano notes.md
$ git add notes.md
$ git commit -m "Shorten the notes"
$ git switch main
$ git log --oneline -1
```

The last line prints `main`'s latest commit: "Shorten the notes" isn't there, and `notes.md` is back to its longer version. `-1` limits `git log` to one commit. Your prompt and paths will look different.

## Try it

The branch `soup-ideas` is ready, and you're on `main`.

1. Switch to `soup-ideas`.
2. Add a basil line, such as `- 1 handful of basil`, under the soup's ingredients in `tomato-soup.md`. The line goes in the middle of the file, so use a text editor: `nano tomato-soup.md`, then **Ctrl+O**, Enter, **Ctrl+X**.
3. Commit it on `soup-ideas`, with any message.
4. Switch back to `main`, and look at `tomato-soup.md` there: no basil.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Commit before you switch back. An uncommitted change comes along to `main`.

## Check

`HEAD` is on `main`, and `main` is still the setup's last commit ("Add a shopping list"). `soup-ideas` has one or more commits after `main`'s commit; together they change only `tomato-soup.md`, and its `tomato-soup.md` has a line mentioning basil (any case). Nothing is left uncommitted.

Mistakes tried: the commit made on `main`; still on `soup-ideas` at the end; the basil line never committed (carried to `main`); another file changed on the branch. Two commits on the branch pass.
