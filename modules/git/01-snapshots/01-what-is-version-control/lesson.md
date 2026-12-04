+++
key = "what-is-version-control"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "count only the moments Sam committed: an edit between commits isn't kept on its own."
+++
# What version control is

## Concept

**Version control** keeps a project's history. Instead of copies such as `recipe-final-v2.md`, you keep one set of files and save a **snapshot** of them whenever they reach a point worth keeping. A snapshot records every file exactly as it was, with a short message saying what changed, who made it and when.

**Git** is a version control program. Its snapshots are called **commits**, and a folder whose history Git keeps is a **repository** ("repo" for short).

This course builds on the Shell course's **Finding your way** and **Reading and redirecting**: moving between folders, and saving output to a file with `>` and `>>`.

Git only knows what you've committed. When you edit a file after a commit, the edit is in the file, but Git has no copy of it until you commit again. So you can go back to any commit, but never to an edit you didn't commit.

## Example

Sam writes a pancake recipe.

1. Monday: writes it and commits.
2. Tuesday: changes the milk to two cups and commits.
3. Wednesday: adds blueberries, but doesn't commit.

Git can bring back **2** versions of the recipe: Monday's and Tuesday's. The blueberries are only in the file itself.

## Try it

Predict the result. Sam writes a soup recipe:

1. Writes the ingredients and commits.
2. Writes the method and commits.
3. Adds more salt and commits.
4. Rewrites the method in the morning, rewrites it again in the afternoon, then commits.
5. Deletes a line, and doesn't commit.

How many versions of the recipe can Git bring back? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 4: one for each commit. The morning rewrite was replaced before the commit in step 4, so Git never saw it, and the deleted line in step 5 was never committed. `6` or `7` counts every edit; `5` counts the uncommitted deletion.
