+++
key = "git-tag"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git tag: naming a commit

## Concept

A **tag** is a name for one commit, such as `v2.1` for a release. A branch moves on with every commit; a tag stays where you put it.

There are two kinds:

- a **lightweight** tag is only the name: `git tag try-this`;
- an **annotated** tag also stores who made it, when, and a message. Use these for releases: `git tag -a v2.1 -m "Spring menu"`.

Both tag the commit you're on, unless you add which commit at the end: its short hash from `git log --oneline`, or a branch name.

`git tag` lists the tags, `git show v2.1` shows a tag and its commit, and `git tag -d v2.1` deletes a tag, so you can make it again.

`git log --oneline` shows tags beside their commits.

## Example

Tagging an older commit, in another repository:

```
$ git log --oneline
c7d1e44 Add the agenda
b2e5f90 Add the club rules
3f9e2a1 Start the club notes
$ git tag -a v0.9 -m "Rules agreed" b2e5f90
$ git log --oneline
c7d1e44 Add the agenda
b2e5f90 (tag: v0.9) Add the club rules
3f9e2a1 Start the club notes
```

The ID at the end of `git tag` is the one beside "Add the club rules". Your prompt and paths will look different. Your IDs will be different.

## Try it

Your work folder is Sam's recipe book. The commit "Add curry" was the first version Sam was happy to share.

Mark it as release `v1.0` with an **annotated** tag and any message. Then check with `git log --oneline` and `git show v1.0`. (`git show` may open a pager on long output: press `q` to leave it.)

Press **Check** when you're done. Press **Reset** to start again.

## Hint

"Add curry" isn't the newest commit, so `git tag` needs its short hash at the end, copied from `git log --oneline`.

## Check

`main` keeps its six commits, a tag named exactly `v1.0` exists, it points (after peeling) at the commit whose subject is "Add curry", and it's an annotated tag object, not a lightweight one.

Mistakes and their messages: the tag on the newest commit (names the commit it's on); a lightweight tag ("lightweight"); `V1.0` or `1.0` (names the near miss).
