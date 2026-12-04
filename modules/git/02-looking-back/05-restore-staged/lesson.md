+++
key = "restore-staged"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Unstaging a file: git restore --staged

## Concept

Staged something that isn't ready? Take it back out of the staging area with `--staged`:

```
$ git restore --staged notes.md
```

This **unstages** the file: the next commit won't include its changes. Your edits stay in the file, untouched. They're now just unstaged changes, listed under "Changes not staged for commit", ready to finish and stage later.

That's the difference from the last lesson:

| Command | Staging area | Your file |
| --- | --- | --- |
| `git restore notes.md` | unchanged | edits thrown away |
| `git restore --staged notes.md` | file unstaged | edits kept |

`git status` reminds you of both: under "Changes to be committed" it suggests `git restore --staged` to unstage.

## Example

```
$ git status --short
M  rota.md
$ git restore --staged rota.md
$ git status --short
 M rota.md
```

In the short form, the first column is the staging area and the second your files. The `M` moved from the first column to the second: the change is still there, just no longer staged. Your prompt and paths will look different.

## Try it

Sam ran `git add` on two files. The change to `tomato-soup.md` is finished. The change to `pancakes.md` is half done: a Toppings section with nothing in it yet.

1. Unstage `pancakes.md`, keeping its edits in the file.
2. Commit the soup change, with any message.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Without `--staged`, `git restore` works on your file, not on the staging area: the pancake change would stay staged.

## Check

Exactly one new commit after "Add a shopping list". It changes `tomato-soup.md` and not `pancakes.md`. The working `pancakes.md` still has its `## Toppings` section.

Mistakes tried: committing both (no unstaging); `git restore pancakes.md` without `--staged` (still staged, so committed); `git restore --staged --worktree pancakes.md` (edits lost); no commit.
