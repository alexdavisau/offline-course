+++
key = "git-commit"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git commit: save a snapshot

## Concept

`git commit -m "message"` saves everything in the staging area as a new commit. Only staged changes go in.

The **message** (after `-m`, in quotes) says what the commit does, for whoever reads the history later, you included. Keep it short and start with a verb: `Fix the oven temperature`, not `stuff`.

Git also records the **author**, a name and email address, and the date. This course's repositories already have their author set: Sam Learner.

Always give `-m`. Without it, Git opens a text editor for the message: vi, or nano on Ubuntu and WSL, or the editor you've set for Git. To leave with no commit made: in vi, press Esc, type `:q!`, Enter; in nano, press **Ctrl+X**: the message is still empty, so Git makes no commit.

## Example

Committing a staged `shopping.txt`:

```
$ git commit -m "Add a shopping list"
[main a1b2c3d] Add a shopping list
 1 file changed, 3 insertions(+)
 create mode 100644 shopping.txt
```

The first line names the branch, the new commit's short ID and the message. Then it counts what changed. Your IDs will be different.

Your prompt and paths will look different.

## On your own repositories

Outside this course, Git needs your name and email once before your first commit:

```
$ git config --global user.name "Your Name"
$ git config --global user.email you@example.com
```

Don't run them in the course terminal: this course's repositories already have their author, and `--global` would change your own computer's settings.

## Try it

This lesson's work folder is Sam's recipe book, with one commit and a finished, untracked `pancakes.md`.

1. Stage `pancakes.md`.
2. Commit it, with a message that says what the commit does.
3. Run `git status`: it should say there's nothing to commit.

Press **Check** when you're done. Press **Reset** to start again from before the commit.

## Hint

A commit only holds what's staged: if Git says `nothing added to commit`, stage the file first.

## Check

The history must have a new commit after "Start the recipe book" whose snapshot holds `pancakes.md`, with no change to `pancakes.md` left staged or unstaged. Any message passes, and so does more than one new commit. Staged but not committed fails; so does a commit that doesn't hold the recipe (`--allow-empty`).
