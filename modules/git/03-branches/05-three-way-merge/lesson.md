+++
key = "three-way-merge"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Merging two lines of work: the merge commit

## Concept

When **both** branches have new commits since they parted, Git can't just slide a name forward. It compares three snapshots: the commit where the branches parted (their **merge base**) and the latest commit on each side. Changes made on either side are combined, and Git saves the result as a **merge commit**: a commit with **two parents**, one from each branch.

Git writes the merge commit's message for you ("Merge branch 'drafts'") and opens a text editor so you can change it (vi, or nano on Ubuntu and WSL, or the editor you've set for Git). Add `--no-edit` to keep Git's message without opening an editor:

```
$ git merge --no-edit drafts
```

If an editor opens anyway, accept the message: in vi press Esc, type `:wq` and press Enter; in nano press **Ctrl+X**.

`git log --oneline --graph` draws the history with lines, so you can see the two sides join.

## Example

```
$ git merge --no-edit fix
Merge made by the 'ort' strategy.
 notes.md | 1 +
 1 file changed, 1 insertion(+)
$ git log --oneline --graph -4
*   7c41d0e Merge branch 'fix'
|\
| * 2b9e5f3 Fix a typo in the notes
* | e81a6c4 Add a heading
|/
* 3f9e2a1 Start the notes
```

Older Git says 'recursive' instead of 'ort'. Your IDs will be different. Your prompt and paths will look different.

## Try it

Sam added basil to the soup on the branch `soup-ideas`. Since then, `main` has moved on too: basil went on the shopping list there. You're on `main`.

1. Look at both sides: `git log --oneline main` and `git log --oneline soup-ideas`.
2. Merge `soup-ideas` into `main`, with a merge commit.
3. Look at the result with `git log --oneline --graph`, and check `tomato-soup.md`: the basil is there now.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The branch you're on receives the work. Stay on `main` and name `soup-ideas` in the merge.

## Check

`HEAD` is on `main`. `main`'s latest commit has two parents: first the setup's `main` commit ("Add basil to the shopping list"), then `soup-ideas`, which hasn't moved ("Add basil to the soup"). Its `tomato-soup.md` has the basil line and its `shopping.txt` has basil. No merge is left half done and nothing is uncommitted.

Mistakes tried: merging `main` into `soup-ideas` (on the wrong branch); `git merge --squash` then a commit (one parent); no merge.
