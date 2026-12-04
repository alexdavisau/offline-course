+++
key = "commit-messages"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Writing good commit messages

## Concept

On a team, your messages are how others (and you, later) find out what changed and why. Most teams follow the same shape:

- a **subject** line of 50 characters or fewer, starting with a capital letter, with no full stop;
- written as a command, the way you'd finish "This commit will…": "Add", "Fix", "Remove", not "Added" or "Adding";
- then a blank line, then a **body** saying *why*. The diff already shows *what*.

`git log --oneline` shows only subjects, which is why they must be short and clear.

Give `-m` twice to write both parts: the first is the subject, the second the body, and Git puts the blank line between them.

```
$ git commit -m "Subject" -m "Why it changed."
```

`git log -1` shows the last commit's whole message.

## Example

```
$ git commit -m "Shorten the meeting time" -m "Members asked to finish by 8 pm."
$ git log -1
commit 5a8c2e0d9b7f41c3a6e2d8f0b1c4e7a9d3f6b2c8
Author: Sam Learner <sam@example.com>
Date:   Tue Mar 3 10:00:00 2026 +1100

    Shorten the meeting time

    Members asked to finish by 8 pm.
```

Your prompt and paths will look different. Your IDs will be different. So will the date.

## Try it

Your work folder is Sam's recipe book. A change to `tomato-soup.md` is already staged: the salt is cut from 2 teaspoons to 1, because the stock is already salty.

1. See the change with `git diff --staged`.
2. Commit it with a good subject line and a body that says why.
3. Read it back with `git log -1`.

Press **Check** when you're done. If the message isn't right, press **Reset** and commit again.

## Hint

Two `-m` options, subject first. Start the subject with a command such as "Cut", keep it short, and leave off the full stop.

## Check

Exactly one new commit, holding the "1 teaspoon salt" change. Its subject (line 1 of the message) is 50 characters or fewer, counted as characters, not bytes, starts with a capital letter (A to Z), doesn't end with `.`, and its first word doesn't end in "ed" or "ing" (a list of real commands such as "Need", "Feed" and "Bring" is allowed). The body isn't empty, and the message's second line is blank. The check can't tell whether the body really says why: that's for the learner.

Mistakes and their messages: one `-m` only (no body); "Reduced salt" (past tense); a subject ending in a full stop; a subject over 50 characters.
