+++
key = "gitignore"
work_area = "terminal"
needs_setup = "get-set-up"

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
timeout_secs = 10
+++
# Ignoring junk: .gitignore

## Concept

Some files should never be committed: scratch notes, files your computer makes by itself, big photos. A file called `.gitignore` at the top of the repository lists them, one **pattern** per line:

```
# lines starting with # are comments
draft.txt
*.bak
cache/
```

- a plain name, `draft.txt`, matches a file of that name in any folder;
- `*` stands for any run of characters, so `*.bak` matches every name ending `.bak`;
- a name ending in `/`, `cache/`, matches that folder and everything in it.

Matching files vanish from `git status` and `git add .` skips them. Commit `.gitignore` itself, so the rules are kept with the project.

Ignoring only works on files Git isn't tracking yet. A file already staged or committed stays tracked.

A name starting with `.` is hidden from plain `ls`; `ls -a` shows it.

## Example

```
$ git status --short
?? build/
?? debug.log
$ nano .gitignore
$ cat .gitignore
build/
*.log
$ git status --short
?? .gitignore
```

`??` marks a file Git isn't tracking. Once `.gitignore` names them, only `.gitignore` itself is left to commit. Your prompt and paths will look different.

## Try it

`git status` lists three things that don't belong in Sam's recipe book: `notes.tmp` (scratch notes), `.DS_Store` (a file macOS makes in folders) and `photos/` (big photos).

1. Make a `.gitignore` that hides all three, and nothing else. As in **Snapshots**, `echo` with `>>` adds one line at a time, making the file if it isn't there yet:

   ```
   $ echo 'notes.tmp' >> .gitignore
   ```

   Or write all the lines in a text editor: `nano .gitignore`, then **Ctrl+O**, Enter, **Ctrl+X**.
2. Check with `git status` that only `.gitignore` is left.
3. Commit `.gitignore`, with any message.

If `.DS_Store` doesn't appear in `git status`, your own Git settings already hide it: list it anyway.

Keep the three junk items on disk: ignoring isn't deleting. Press **Check** when you're done. Press **Reset** to start again.

## Hint

A pattern like `*` alone would hide everything, recipes too. Write one line per item, and a `/` after the folder.

## Check

`.gitignore` exists, is in the latest commit, and has no uncommitted changes. `notes.tmp`, `.DS_Store` and `photos/pancakes.jpg` are still on disk, not tracked, and ignored (`git check-ignore`). `curry.md` and `desserts/lemon-slice.md` (files a recipe book would track) are not ignored.

Mistakes tried: `.gitignore` written but not committed; the junk deleted; the junk committed along with `.gitignore` (`git add .` first); `*` as the only pattern; `.DS_Store` left out.
