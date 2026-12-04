+++
key = "why-conflicts"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "On `main`, Sam changes the soup's `- 1 onion` line to `- 2 onions`. On the branch `soup-ideas`, Sam changes the same line to `- 1 red onion`. What happens when Sam merges `soup-ideas` into `main`?"
hint = "compare each side with the starting version. Did both sides change the same line?"

[[check.items.options]]
text = "Git merges it on its own"

[[check.items.options]]
text = "the merge stops with a conflict"
correct = true
why = "Both sides changed the same line in different ways, so Git can't know which you want."

[[check.items]]
label = "Item 2"
question = "On `main`, Sam edits `shopping.txt`. On the branch `breakfast`, Sam edits `pancakes.md`. What happens when Sam merges `breakfast` into `main`?"
hint = "a conflict needs both sides to change the same lines."

[[check.items.options]]
text = "Git merges it on its own"
correct = true
why = "Each file was changed on one side only, so Git takes both changes."

[[check.items.options]]
text = "the merge stops with a conflict"

[[check.items]]
label = "Item 3"
question = "On `main` and on the branch `tidy`, Sam makes exactly the same change: `- 2 cups stock` becomes `- 3 cups stock`. Nothing else differs. What happens when Sam merges `tidy` into `main`?"
hint = "is there anything for Git to choose between?"

[[check.items.options]]
text = "Git merges it on its own"
correct = true
why = "Both sides want the same line, so there's nothing to choose: Git keeps it."

[[check.items.options]]
text = "the merge stops with a conflict"
+++
# Why conflicts happen

## Concept

A three-way merge compares each branch with the commit where they split, their **merge base**. For each part of each file, Git asks: who changed it since then?

- Only one side changed it: Git takes that change.
- Neither changed it: it stays as it was.
- Both changed it in the same way: Git keeps it once.
- **Both changed the same lines in different ways:** Git can't know which you want.

That last case is a **conflict**. Git doesn't guess. It merges everything else, then stops halfway, leaves both versions in the file and waits for you to decide. The merge isn't committed until you do.

Conflicts aren't errors, and nothing is lost. They're Git asking a question only a person can answer.

## Example

The base pancake recipe ends with `2. Cook on a hot pan.`

- `main` adds a new first line to the file, `Serves 4`.
- The branch `crispy` changes the last line to `2. Cook on a very hot pan.`

The two changes are in different places, so `git merge crispy` takes both: the result has `Serves 4` at the top and the very hot pan at the bottom.

## Try it

Pick an answer for each item: does the merge go through on its own, or stop with a conflict? Then press **Check**. Press **Reset** to clear your picks.

## Hint

For each item, ask what each side changed since the split, and whether both changed the same line differently.

## Check

Three questions. Item 1: the same line changed two ways, a conflict. Item 2: different files, merged on its own. Item 3: the same change on both sides, merged on its own (the likely trap: "both changed it" sounds like a conflict).
