+++
key = "git-log"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# git log: read the history

## Concept

`git log` lists the commits, newest first. Each one shows its **ID** (a long code that names that commit; Git also calls it a hash), its author, its date and its message. When the list is longer than the screen, Git shows it one screen at a time: press Space for more, and `q` to leave.

`git log --oneline` is the short form: one line per commit, a short ID and the message.

As in **Finding your way**, `>` and a file name after a command save its output in that file instead of showing it.

## Example

A repository with two commits:

```
$ git log
commit 9f8e7d6c5b4a39281706f5e4d3c2b1a098765432 (HEAD -> main)
Author: Sam Learner <sam@example.com>
Date:   Mon Mar 2 10:00:00 2026 +1100

    Plant the tomatoes

commit 0a1b2c3d4e5f60718293a4b5c6d7e8f901234567
Author: Sam Learner <sam@example.com>
Date:   Mon Mar 2 09:00:00 2026 +1100

    Start the garden plan
$ git log --oneline
9f8e7d6 (HEAD -> main) Plant the tomatoes
0a1b2c3 Start the garden plan
$ git status > status.txt
```

The last line prints nothing: the status went into `status.txt`. Your IDs will be different.

Your prompt and paths will look different.

## Try it

This lesson's work folder is Sam's recipe book, with a few commits already made.

1. Run `git log` and read it: how many commits are there, and which one added the soup?
2. Run `git log --oneline` to see the short form.
3. Save the short form of the whole log in a file called `history.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Put `>` and the file name after the short-form command, all on one line.

## Check

`history.txt` must hold the one-line log of the whole history, newest first: one line per commit (five), each starting with that commit's short ID and ending with its message. Colour codes and a `(HEAD -> main)` label, which some Git settings add, are allowed. The long form (`git log > history.txt`), part of the log (`-3`), another command's output, or no file fail.
