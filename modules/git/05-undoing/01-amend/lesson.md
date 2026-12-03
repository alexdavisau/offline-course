+++
key = "amend"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Fixing the last commit

## Concept

Just committed, then spotted a typo in the message, or a forgotten change? Fix the commit instead of adding another:

```
$ git commit --amend -m "Better message"
```

`--amend` replaces your newest commit with a new one. The new commit holds whatever the old one held, plus anything you've staged since, with the message you give. Stage the forgotten change first with `git add`. To keep the old message, write `--no-edit` instead of `-m "…"`.

Without either, a text editor opens for the message (vi, or nano on Ubuntu and WSL, or the editor you've set for Git). To keep the message shown, press Esc, type `:wq` and press Enter in vi, or press **Ctrl+X** in nano.

The old commit leaves the branch's history: `git log` shows only the new one. So amend only commits nobody else has yet. **Remotes** explains sharing.

## Example

```
$ git log --oneline -1
9c2e1f4 Add soup
$ git add tomato-soup.md
$ git commit --amend -m "Add tomato soup"
[main b71d03a] Add tomato soup
...
$ git log --oneline -1
b71d03a Add tomato soup
```

The hash changed: it's a new commit.

Your prompt and paths will look different. Your IDs will be different.

## Try it

Sam's newest commit adds the shopping for the lemon slice, but it forgot the lemons, and its message says "lemmon".

1. Add a line `lemons` to the end of `shopping.txt`: `echo 'lemons' >> shopping.txt` does it, or use a text editor (`nano shopping.txt`, then **Ctrl+O**, Enter and **Ctrl+X**).
2. Stage it, then amend the commit, with this message:

```
Shop for the lemon slice
```

`git log --oneline` should show the same number of commits as before, with the new message on top. Press **Check** when you're done. Press **Reset** to start again.

## Hint

If `git log` shows both messages, you made a new commit rather than amending: press **Reset** and use `--amend`.

## Check

`main` must still have six commits, the newest one's parent being "Add lemon slice". Its message must be "Shop for the lemon slice" (capitals and a full stop at the end don't matter) and its `shopping.txt` must list `lemons` as well as the six starting items. Nothing may be left uncommitted.

Mistakes and their messages: a new commit instead of an amend; the message fixed but `lemons` not staged first; `lemons` amended in but the message still saying "lemmon".
