+++
key = "dessert-branch"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["what-is-a-branch", "branch-and-switch", "commit-on-a-branch", "fast-forward", "three-way-merge"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "dessert work done on its own branch"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "branch"]
timeout_secs = 10

[[check.items]]
name = "lemon slice recipe added"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "recipe"]
timeout_secs = 10

[[check.items]]
name = "README has a Desserts section"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "readme"]
timeout_secs = 10

[[check.items]]
name = "lemons on the shopping list, on main"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "shopping"]
timeout_secs = 10

[[check.items]]
name = "desserts merged into main"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "merged"]
timeout_secs = 10
+++
# Project: a dessert branch

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught, together, to grow the recipe book on a branch while `main` moves on.

## Example

One step of the pattern, in a different project: starting a branch and making its first commit.

```
$ git switch -c rota-2027
$ nano rota.md
$ git add rota.md
$ git commit -m "Start next year's rota"
```

Your prompt and paths will look different.

## Try it

Sam's recipe book is getting a dessert section. Work on it on a branch, so `main` stays usable meanwhile.

1. Make a branch called `desserts` and work on it.
2. On `desserts`, add a recipe in a new folder: `desserts/lemon-slice.md`, whose first line is `# Lemon slice`. Write what you like under it.
3. Also on `desserts`, add a section to `README.md` with the heading line `## Desserts`, listing the lemon slice under it.
4. Commit that work on `desserts` (one commit or more).
5. Meanwhile, `main` needs something too. Switch to `main`, add a line `lemons` to `shopping.txt`, and commit it there.
6. Merge `desserts` into `main`. Keep the `desserts` branch afterwards: the check looks at it.

Make the new folder with `mkdir desserts`. Every change here adds lines at the end of a file, so `echo` with `>>`, as in **Snapshots**, does it all:

```
$ echo '## Notes' >> rota.md
```

Or use a text editor: `nano README.md`, then **Ctrl+O**, Enter, **Ctrl+X**.

Finish on `main` with nothing left uncommitted. Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from the recipe book.

## Hint

The shopping list change belongs on `main`, so `main` has moved on by the time you merge. That's why this merge makes a merge commit.

## Check

Five goals, each checked on its own. The setup's last commit is found by its message ("Add a shopping list").

- **dessert work done on its own branch:** a branch `desserts` exists, has new commits after the setup's commit, `main`'s own line of commits (`--first-parent`) doesn't touch `desserts/`, and once merged, `desserts` brought commits that `main` (the merge's first parent) lacked. A deleted `desserts` after a merge gets its own message; so does a lemons commit made on `main` before `desserts` started.
- **lemon slice recipe added:** `desserts`'s latest commit has `desserts/lemon-slice.md`, whose first line is `# Lemon slice` (any case, spaces at the end allowed).
- **README has a Desserts section:** `desserts`'s `README.md` has a `## Desserts` line and still starts with `# Sam's recipe book`.
- **lemons on the shopping list, on main:** a commit on `main`'s own line, not on `desserts`, changes `shopping.txt`, and `main`'s `shopping.txt` has a `lemons` line (any case).
- **desserts merged into main:** `HEAD` is on `main`, `main`'s latest commit is a merge commit whose second parent is `desserts`, it holds the recipe, the README section and the lemons, no merge is left half done and nothing is uncommitted.

It draws on: What a branch is; Making and switching branches; Committing on a branch; Merging when nothing else changed: fast-forward; and Merging two lines of work: the merge commit.
