+++
key = "git-status"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|it[’']?ll be|it will be|under|in)\s+)*(the\s+)?["“'‘]?(changes\s+)?(not\s+staged|unstaged)(\s+for\s+commit)?(\s+changes)?:?["”'’]?(\s+(heading|section))?(\s*[.,;(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "a file Git already tracks that you changed and saved, but didn't add."
+++
# git status: what is where

## Concept

`git status` tells you where each change is. It lists files under up to three headings:

- **Changes to be committed**: staged, ready for the next commit.
- **Changes not staged for commit**: a **tracked** file, one Git already has in a commit, that you changed but haven't added.
- **Untracked files**: files Git has never been told about. They're in no commit and not staged.

With nothing to list, it says `nothing to commit, working tree clean`. It also names the branch you're on, and Git often adds hints in brackets about what to type next.

## Example

Sam's last commit holds `README.md`. Sam edits `README.md` and runs `git add README.md`, then creates `shopping.txt`:

```
$ git status
On branch main
Changes to be committed:
  (use "git restore --staged <file>..." to unstage)
	modified:   README.md

Untracked files:
  (use "git add <file>..." to include in what will be committed)
	shopping.txt
```

Your prompt and paths will look different.

## Try it

Predict the result. Sam's last commit holds `README.md` and `pancakes.md`. Sam edits `pancakes.md` and saves it. Then Sam creates `curry.md` and runs `git add curry.md`.

When Sam runs `git status`, under which heading is `pancakes.md`? Type the heading in the answer box, then press **Check**. Press **Reset** to clear your answer.

You'll run `git status` yourself from the next lesson on.

## Hint

Was `pancakes.md` ever added after the edit?

## Check

The answer must name the **Changes not staged for commit** heading: `pancakes.md` is tracked (it's in the last commit) and was changed, but never added. Accepted forms include `Changes not staged for commit`, `not staged`, `unstaged`, a lead-in such as `under` or `it's under`, and a reason after a comma or `because`. `Changes to be committed` (that's `curry.md`) and `Untracked files` fail.
