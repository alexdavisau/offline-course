+++
key = "fetch-pull-push"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# fetch, pull and push

## Concept

Three commands move commits between your clone and `origin`:

- `git fetch` downloads the remote's new commits. It doesn't touch your files or your `main`: it moves `origin/main`, your clone's record of where `main` is on the remote.
- `git pull` is a fetch, then a merge of `origin/main` into the branch you're on. When you have no new commits of your own, the merge just moves your branch forward.
- `git push` uploads your new commits and moves the remote's branch to match yours.

A push is refused if the remote has commits you don't have yet, so nobody's work is overwritten:

```
 ! [rejected]   main -> main (fetch first)
```

So pull before you push.

`git log --oneline --all` shows `origin/main` next to your own branches.

## Example

```
$ git pull
Updating 3f9e2a1..8c41d07
Fast-forward
 notes.md | 2 ++
 1 file changed, 2 insertions(+)
$ git add plan.md
$ git commit -m "Add the plan"
$ git push
To /home/sam/work/club.git
   8c41d07..b2e5f90  main -> main
```

Your prompt and paths will look different. Your IDs will be different.

## Try it

Your work folder holds `shared.git` and Sam's clone of it, `recipes`. Since Sam cloned, Priya has pushed a curry recipe to `shared.git`. Sam has also written `shopping.txt`, which isn't committed yet.

In `recipes`:

1. Pull Priya's commit, and check that `curry.md` has arrived.
2. Commit `shopping.txt`, with any message.
3. Push your commit to `shared.git`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Do the steps in order. If the push is refused, the remote has something you don't. If you'd already committed, a plain `git pull` may stop and ask how to combine the two lines of work: `git pull --no-rebase --no-edit` merges them, then push again.

## Check

In `recipes`, `main` must hold Priya's commit (found by her email) and a commit holding `shopping.txt`, no merge may be in progress, and `shared.git`'s `main` must be the same commit as `recipes`'s `main`. A learner who commits before pulling and then merges still passes.

A forced push that removed Priya's commit from `shared.git` fails with its own message.

Mistakes and their messages: committed but never pushed ("shared.git doesn't have your new commit yet"); committed and pushed without pulling, so the push was refused ("Priya's curry commit isn't in your main yet"); pulled only.
