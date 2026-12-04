+++
key = "what-is-a-remote"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "commits only move when someone pushes or fetches, and Priya has done neither since Sam pushed."
+++
# What a remote is

## Concept

So far your repository has lived in one folder. A **remote** is another copy of the same repository, somewhere else, that you swap commits with. A team shares one remote, and each person works in their own copy of it, called a **clone**.

The shared copy is usually a **bare repository**: history only, with no working files, so nobody edits in it directly. By habit its folder name ends in `.git`.

Your clone calls its remote `origin`. Nothing moves between the two by itself:

- **push** sends your new commits to the remote;
- **fetch** brings the remote's new commits into your clone.

Until you push, your commits are only in your clone. Until you fetch, you can't see anyone else's.

## Example

A shared repository holds 4 commits. Sam and Priya each clone it, so each clone holds 4 too.

Priya makes 2 commits and pushes them:

- the shared repository now holds **6**;
- Sam's clone still holds **4**: Sam hasn't fetched;
- Priya's clone holds **6**.

When Sam fetches, Sam's clone gets Priya's 2 commits as well.

## Try it

A shared repository holds 3 commits. Sam and Priya each clone it.

Sam makes 2 commits and pushes them. Then Priya makes 1 commit of her own. She doesn't push, and she doesn't fetch.

How many commits does **Priya's clone** hold now? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Count what Priya started with, then add only what she did herself.

## Check

The answer must be 4: the 3 she cloned plus her own 1. Sam's 2 commits reached the shared repository (which holds 5) but not Priya's clone, since she hasn't fetched. Likely mistakes: 6 (counting everything), 5 (the shared repository's count) and 3 (forgetting her own commit).
