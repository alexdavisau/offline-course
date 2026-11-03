+++
key = "grep-recursive"
revision = 1
work_area = "terminal"
editable = ["share/budget.csv", "share/finance/invoices.csv", "share/finance/q3-costs.csv", "share/ops/fleet.csv", "share/ops/handover.md", "share/ops/rosters/november.txt", "share/ops/rosters/notes.md", "share/readme.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# grep -r: searching inside every file

## Concept

`find` looks at names. To look **inside** files, in a folder and every folder below it, give grep `-r` (recursive) and a folder instead of a file:

```
$ grep -r 'invoice' letters
```

prints each matching line, with its file's path in front. Add `-l` and it prints only the **names** of the files that match, each once:

```
$ grep -rl 'invoice' letters
```

Always name the folder: on some systems `grep -r` with no folder waits for typed input instead of searching.

## Example

```
$ grep -rl 'gluten free' recipes
recipes/cakes/banana.txt
recipes/bread.txt
```

Your prompt and paths will look different.

## Try it

Larkspur's staff tag notes about problems with `#incident`. Save the **names** of the files under `share` that mention `#incident`, one per line, in a new file, `tagged.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Put `'#incident'` in single quotes. In bash, a word starting with `#` begins a comment, so the rest of the line, folder and `>` included, is ignored: grep complains it has nothing to search for, and no file is made.

## Check

`tagged.txt` must list exactly the 3 files under `share` that contain `#incident` (written into the check), in any order.

Mistakes and their messages: no `-l` (matching lines saved too); `#` unquoted (in bash, grep prints a usage error and no `tagged.txt` is made, so the message for a missing file mentions the quotes; in zsh the unquoted word works); empty file (grep found nothing); `incident` without the `#` (lists `share/readme.txt` too).
