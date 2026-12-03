+++
key = "what-is-a-branch"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "You're on `main`, which points at commit C3 (after C1 and C2). You make a new branch called `ideas` and stay on `main`. What does making `ideas` add to the repository?"
hint = "think about what a branch is made of."

[[check.items.options]]
text = "A copy of C1, C2 and C3, kept for `ideas`"

[[check.items.options]]
text = "Only a new name, `ideas`, pointing at C3"
correct = true
why = "A branch is just a name for one commit, so making one copies nothing."

[[check.items.options]]
text = "A new, empty commit for `ideas` to start from"

[[check.items.options]]
text = "Copies of all the files, in a new folder"

[[check.items]]
label = "Item 2"
question = "Both `main` and `ideas` point at C3, and you're on `main`. You commit C4. Where do the two branches point now?"
hint = "only the branch you're on moves when you commit."

[[check.items.options]]
text = "`main` at C4, `ideas` at C3"
correct = true
why = "Committing moves only the current branch, `main`; `ideas` stays where it was made."

[[check.items.options]]
text = "Both at C4"
why = "That would mean every branch moves on every commit, and then branches couldn't keep work apart."

[[check.items.options]]
text = "`main` at C3, `ideas` at C4"

[[check.items.options]]
text = "Both at C3: C4 isn't on any branch"
+++
# What a branch is

## Concept

Each commit remembers the commit before it, its **parent**. So the history is a chain: C1 ← C2 ← C3.

A **branch** is a name pointing at one commit in that chain. `main` is a branch: it's just the name for your newest commit. A branch holds no files and no copies; Git stores it as a tiny file holding one commit's ID.

Making a new branch adds another name, pointing at the commit you're on. Nothing is copied.

Git also keeps `HEAD`, which says which branch you're **on**.

When you commit, the new commit's parent is the commit your branch points at, and then **only your current branch** moves forward to the new commit. Every other branch stays where it was.

That's how branches keep work apart: two names, each moving only when you commit on it.

## Example

The history is C1 ← C2. Two branches, `main` and `fix`, both point at C2, and `HEAD` says you're on `fix`. You commit twice:

```
C1 ← C2 ← C3 ← C4
     ↑         ↑
    main      fix (HEAD)
```

`fix` moved forward twice; `main` still points at C2.

## Try it

Pick an answer for each item, then press **Check**. Press **Reset** to clear your picks.

## Check

Item 1 tests that a branch is only a name, so making one copies nothing. Item 2 tests that a commit moves only the current branch. The key is in the front matter.
