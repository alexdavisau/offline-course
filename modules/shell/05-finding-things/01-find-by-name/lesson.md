+++
key = "find-by-name"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["budget.csv", "share/budget.csv", "share/finance/invoices.csv", "share/finance/q3-costs.csv", "share/ops/fleet.csv", "share/ops/handover.md", "share/ops/rosters/november.txt", "share/ops/rosters/notes.md", "share/readme.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# find: searching by name

## Concept

`ls` shows one folder. `find` searches a folder **and every folder below it**, and prints the path of each match:

```
$ find music -name '*.mp3'
```

lists every `.mp3` anywhere inside `music`: first the place to search, then `-name` and a pattern. The pattern uses the `*` and `?` you met in **Files and folders**, and must match the whole name.

**Quote the pattern.** Unquoted, the shell reads `*.mp3` first and swaps it for matching names in the folder you're in, before `find` ever sees it. zsh may stop with `no matches found`; bash, or zsh when something does match, quietly hands `find` the wrong name.

## Example

```
$ find garden -name '*.txt'
garden/plan.txt
garden/beds/roses.txt
garden/beds/herbs.txt
```

Your prompt and paths will look different.

## Try it

Your work folder holds `share/`, a copy of Larkspur's shared drive, with folders inside it. There's also a `budget.csv` loose in the work folder.

Save the path of every `.csv` file **under `share`** in a new file, `csv-files.txt`, in the work folder.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

If only one file turns up, the shell got to the pattern first: put it in single quotes.

## Check

`csv-files.txt` must list exactly the 4 `.csv` paths under `share` (written into the check), in any order; a leading `./` doesn't matter.

Mistakes and their messages: unquoted pattern (the shell swaps it for `budget.csv`, so only `share/budget.csv` is found); the work folder searched (lists `budget.csv`); other files listed; saved inside `share`.
