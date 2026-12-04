+++
key = "git-bisect"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git bisect: finding a bad commit

## Concept

`git bisect` finds the commit that broke something by halving the search each time: 1,000 commits take about 10 tests.

```
$ git bisect start
$ git bisect bad
$ git bisect good <commit>
```

Put a commit that worked, its ID or a tag, in place of `<commit>`. `bad` marks the commit you're on. Git then checks out one halfway between: test it, and tell Git `git bisect good` or `git bisect bad`. It repeats until it prints "<ID> is the first bad commit". While bisecting you're on no branch; `git status` calls it a detached HEAD.

`sh test.sh` runs a script. If one can do the test, exiting 0 for good and anything else for bad, Git can run it on each commit for you:

```
$ git bisect run sh check.sh
```

`git bisect reset` ends the bisect and takes you back where you started.

## Example

```
$ git bisect start
$ git bisect bad
$ git bisect good v0.9
Bisecting: 2 revisions left to test after this (roughly 2 steps)
...
$ sh check.sh
agenda: ok
$ git bisect good
Bisecting: 0 revisions left to test after this (roughly 1 step)
...
```

The `...` lines stand for output left out here. Git goes on like this until it names the commit. Your prompt and paths will look different.

## Try it

Your work folder is Sam's recipe book. `test.sh` checks that the pancakes still ask for flour: `sh test.sh` prints `pancakes: ok`, or fails. It fails now, but it passed at the tag `v1.0`.

1. Run `sh test.sh` to see it fail.
2. Bisect between `v1.0` and now, by hand or with `git bisect run`, until Git names the first bad commit.
3. **Leave the bisect open** and press **Check**: it looks at what the bisect found.

Once Check passes, run `git bisect reset`. Press **Reset** to start again.

## Hint

Test each commit Git checks out with `sh test.sh` before you mark it. One wrong mark sends the search the wrong way: if that happens, `git bisect reset` and start again.

## Check

The check works out the first bad commit itself: it runs each commit's own `test.sh`, oldest first along `main`, in a scratch folder. A bisect must be open (`BISECT_START`), with a bad and at least one good mark; no good mark may be on or after the culprit, the bad mark must be on or after it, and only one commit may be left between them (the bad mark is then the culprit: Git has named it).

Mistakes and their messages: no bisect open (including after `git bisect reset`); stopped part-way ("hasn't finished yet"); a bad commit marked good; a good commit marked bad.
