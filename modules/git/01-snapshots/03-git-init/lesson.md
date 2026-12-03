+++
key = "git-init"
work_area = "terminal"
needs_setup = "get-set-up"

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git init: start a repository

## Concept

`git init` turns the folder you're in into a Git repository. It makes a hidden folder called `.git` inside it, where Git will keep every commit. Your own files stay where they are.

A name that starts with a dot is **hidden**: `ls` skips it, and `ls -a` ("all") shows it. Leave `.git` alone: deleting it deletes the whole history.

Git also names the first **branch**, the line of commits you're on. Depending on your Git, it's `main` or `master`, and Git may print a few lines starting `hint:` about it. Either name is fine for now; **Branches** explains them.

## Example

In a folder called `garden`:

```
$ git init
Initialized empty Git repository in /home/sam/garden/.git/
$ ls -a
.  ..  .git
```

`.` and `..` are the folder itself and the one above it; `.git` is the new repository's store. If Git prints `hint:` lines about a default branch name first, ignore them, and don't run the `git config --global` command they suggest.

Your prompt and paths will look different.

## Try it

This lesson's work folder starts empty. Make the work folder itself a Git repository, then use `ls -a` to see what Git made.

Run it in the work folder, where the terminal starts, not in a new folder inside it.

Press **Check** when you're done. Press **Reset** to empty the work folder and start again.

## Hint

The terminal already starts in the work folder, so there's nothing to make or move into first: just the one command, with no folder name after it.

## Check

The work folder itself must be the top of a Git repository (its own `.git`). Any first branch name passes (`main`, `master` or another), and so does `git init .`. A repository made in a folder inside the work folder (`git init recipes`, or `mkdir` then `cd` then `git init`) fails with a message naming that folder.
