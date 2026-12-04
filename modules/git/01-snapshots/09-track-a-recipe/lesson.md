+++
key = "track-a-recipe"
work_area = "terminal"
needs_setup = "get-set-up"
project = true
builds_on = ["what-is-version-control", "git-init", "three-places", "git-status", "git-add", "git-commit", "git-log"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "criteria"

[[check.items]]
name = "at least three commits"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "commits"]
timeout_secs = 10

[[check.items]]
name = "every commit changes the recipe"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "each-changes"]
timeout_secs = 10

[[check.items]]
name = "messages say what changed"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "messages"]
timeout_secs = 10

[[check.items]]
name = "the committed recipe is complete"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "recipe"]
timeout_secs = 10

[[check.items]]
name = "nothing left uncommitted"
[check.items.check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh", "committed"]
timeout_secs = 10
+++
# Project: track a recipe

## Concept

This is the chapter's project. There's no new Git idea in it: you'll write a recipe in stages, and commit each stage, so the history tells the story of how it grew.

You'll need to change a file between commits. Any text editor works. Or, as in **Reading and redirecting**, `echo` with `>>` adds a line to the end of a file, making the file if it isn't there yet:

```
$ echo '- 1 lemon' >> drinks.md
```

Single quotes keep the text in one piece, `#` and all.

## Example

One stage of the pattern, on a different file: adding a line to a recipe Git already tracks, and committing it.

```
$ echo '- a pinch of salt' >> lemonade.md
$ git add lemonade.md
$ git commit -m "Add salt to the lemonade"
```

Your prompt and paths will look different.

## Try it

This lesson's work folder is a new, empty repository with no commits yet. Write a curry recipe in `curry.md`, committing it in at least three stages: say, the title and ingredients, then the method, then a change or an extra step.

By the end, the committed `curry.md` must have:

- a title line starting `# ` (such as `# Chickpea curry`);
- a `## Ingredients` heading with a list under it, each item starting `- `;
- a `## Method` heading with numbered steps under it (`1. `, `2. `).

Every commit must change `curry.md`, and each message must say in a few words what that commit changed. Leave nothing uncommitted at the end. Check your work with `git status` and `git log --oneline`.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from an empty repository.

## Hint

Stage and commit after each stage, before you write the next. `echo ''` adds an empty line, which keeps the sections apart.

## Check

Five named goals, each checked on its own, on the repository's current branch.

- **at least three commits:** the history has three or more commits.
- **every commit changes the recipe:** every commit, the first included, changes `curry.md`.
- **messages say what changed:** each message has at least two words, isn't made only of words like `update`, `commit`, `wip`, `initial`, `final`, `more`, `stuff`, `curry`, `file` or numbers (`Update curry`, `Initial commit`, `Add more stuff`), and no two commits share a message.
- **the committed recipe is complete:** `curry.md` in the newest commit has a `# ` title line, a `## Ingredients` heading (any case, colon allowed) followed by at least one `- ` (or `* `) item, and a `## Method` heading followed by at least one numbered step such as `1. `.
- **nothing left uncommitted:** `curry.md` exists and has no staged or unstaged changes. Other files are ignored.

It draws on: What version control is; git init: start a repository; The three places; git status: what is where; git add: stage a change; git commit: save a snapshot; and git log: read the history.
