+++
key = "git-clone"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git clone: your own copy

## Concept

`git clone` makes your own copy of a repository. Give it where the repository is, then a name for the new folder:

```
$ git clone club.git notes
```

This makes a folder `notes` holding every commit from `club.git`, checks out the `main` branch so its files are there to work on, and records where it came from as the remote `origin`. Leave out the folder name and Git names it after the source, without `.git`.

`git remote -v` lists a repository's remotes and where each one is. Each is listed twice: once for fetching, once for pushing.

In this chapter the remote is a folder next to your clone. On a team it's usually on a server, and its address starts with `https://` or `git@`, but `git clone` works the same way.

## Example

```
$ git clone club.git notes
Cloning into 'notes'...
done.
$ cd notes
$ git remote -v
origin	/home/sam/work/club.git (fetch)
origin	/home/sam/work/club.git (push)
```

Git saved the full path to `club.git`, even though the command gave a short one. Your prompt and paths will look different.

## Try it

Your work folder holds `shared.git`, a bare repository with Sam's recipe book in it. It has no working files: `ls shared.git` shows Git's own files, not recipes.

1. Clone `shared.git` into a new folder called `recipes`.
2. `cd recipes`, then look around with `ls`, `git log --oneline` and `git remote -v`.

Press **Check** when you're done. Press **Reset** to start again from just `shared.git`.

## Hint

Run `git clone` from the work folder, where `shared.git` is, and put `recipes` at the end of the command. Without it, the new folder is called `shared`.

## Check

`recipes` must be a Git repository (not a copy of the bare repository's own files) with a remote `origin` whose path leads to `shared.git`, on branch `main`, with `main` at the same commit as `shared.git`'s `main`, and with `README.md` and `pancakes.md` checked out. `shared.git` must still hold its three commits.

Mistakes and their messages: no folder name, so the clone is called `shared`; `cp -r shared.git recipes` (a copy of the bare repository); `git init recipes` (no `origin`).

`git clone` records the absolute path of `shared.git` (tried with Git 2.53), so a working copy that is moved somewhere else loses its remote. The app never moves it.
