+++
key = "three-places"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "Sam changes `tomato-soup.md` and `curry.md` and saves both. Then Sam runs `git add curry.md`, then commits. What does the new commit hold?"
hint = "only what was staged goes into the commit."

[[check.items.options]]
text = "both changes"

[[check.items.options]]
text = "only the change to `curry.md`"
correct = true
why = "Only `curry.md` was staged. The soup change stays in the working tree, ready for a later commit."

[[check.items.options]]
text = "only the change to `tomato-soup.md`"

[[check.items.options]]
text = "nothing: both files must be added first"

[[check.items]]
label = "Item 2"
question = "`pancakes.md` says 2 eggs. Sam runs `git add pancakes.md`, then changes it to 3 eggs and saves. Without adding again, Sam commits. How many eggs does the commit say?"
hint = "git add copies the file as it is at that moment."

[[check.items.options]]
text = "2"
correct = true
why = "`git add` staged the file while it said 2 eggs. The later change to 3 is only in the working tree."

[[check.items.options]]
text = "3"
why = "The 3 is in the working tree only: it would need another `git add` to be staged."

[[check.items.options]]
text = "both: 2, then 3"

[[check.items.options]]
text = "none: the commit fails because the file changed"
+++
# The three places

## Concept

Git keeps your work in three places:

- The **working tree**: the files in the folder, which you edit as usual.
- The **staging area**: what will go into the next commit. `git add` followed by a file name copies that file, as it is right now, into the staging area. Putting a change there is called **staging** it.
- The **repository**: the commits. Committing saves what is in the staging area as a new commit.

So a change travels from the working tree, to the staging area, to a commit. The staging area lets you choose: change three files, and commit only the two that are ready.

Because `git add` copies the file at that moment, a change made after it isn't staged until you add the file again.

## Example

Sam fixes a typo in `README.md` and saves it.

1. The fix is in the **working tree** only.
2. `git add README.md`: now the staging area has it too.
3. Sam commits: now a commit holds it, and the staging area matches the commit again.

## Try it

Pick an answer for each item, then press **Check**. Press **Reset** to clear your picks.

## Check

| Item | Idea |
| --- | --- |
| Item 1 | Only staged changes go into a commit. |
| Item 2 | `git add` stages the file as it was then; a later edit isn't staged. |
