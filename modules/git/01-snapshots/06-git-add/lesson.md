+++
key = "git-add"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git add: stage a change

## Concept

`git add` followed by a file name stages that file: it copies the file, as it is now, into the staging area. Name several files to stage them all: `git add a.md b.md`.

`git add .` stages every change in the folder you're in (`.` means "this folder"). It's quick, but it stages everything, including work that isn't ready.

Staging changes nothing in the repository's history: there's no new commit until you commit. Run `git status` before and after to see the file move to **Changes to be committed**.

## Example

A repository with one commit, a new `notes.txt` and a new `todo.txt`:

```
$ git add notes.txt
$ git status
On branch main
Changes to be committed:
  (use "git restore --staged <file>..." to unstage)
	new file:   notes.txt

Untracked files:
  (use "git add <file>..." to include in what will be committed)
	todo.txt
```

`new file` means the file isn't in any commit yet.

Your prompt and paths will look different.

## Try it

This lesson's work folder is Sam's recipe book, a repository with one commit. Sam has just written two new recipes: `pancakes.md` is finished, but `tomato-soup.md` is only half written.

1. Run `git status` to see both recipes.
2. Stage `pancakes.md` only. Leave `tomato-soup.md` out, and don't commit yet.
3. Run `git status` again to see the difference.

Press **Check** when you're done. Press **Reset** to start again from the untouched recipe book.

## Hint

`git add .` would stage the unfinished soup too. Name the one file you want instead.

## Check

The staging area must hold `pancakes.md` and nothing else, and the history must still have just its one commit (the README). `tomato-soup.md` staged (as `git add .` or `git add -A` does) fails, and so does a new commit, or staging nothing.
