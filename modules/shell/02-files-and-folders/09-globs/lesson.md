+++
key = "globs"
revision = 1
work_area = "terminal"
editable = ["shopping.txt", "jokes.txt", "cat.jpg", "notes/readme.md"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Using a pattern in a command

## Concept

A pattern can go anywhere a list of file names could. The shell swaps it for the matching names first, so one short command can act on many files:

```
$ mv *.log shed/
```

moves every `.log` file in the working folder into `shed`, however many there are. It works the same with `cp` and `rm`.

A pattern matches names in the folder it names. `*.log` looks in the working folder; `shed/*.log` looks inside `shed`.

With `rm`, a pattern is powerful in both directions: `rm *.log` deletes every match, with no undo. Run `ls` with the same pattern first (`ls *.log`) to see exactly which names it will reach.

## Example

```
$ ls
seeds.csv  tools.csv  plan.pdf  garden
$ mv *.csv garden/
$ ls
plan.pdf  garden
$ ls garden
seeds.csv  tools.csv
```

Your prompt and paths will look different.

## Try it

Your work folder holds `shopping.txt`, `jokes.txt`, `cat.jpg`, and a folder `notes` with `readme.md` inside.

Move every `.txt` file into `notes` with **one** pattern, and leave `cat.jpg` where it is. Try `ls` with your pattern first, to see what it matches.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

The pattern goes where the file names would go: `mv`, then the pattern, then the folder. If the terminal says `no matches found` or `No such file or directory`, no name matched where the pattern looked: the `.txt` files start in the work folder, not in `notes`.

## Check

`notes` must hold `readme.md`, `shopping.txt` and `jokes.txt`, each with its starting line (written into the check), and nothing else; `cat.jpg` must still be in the work folder, unchanged, and no `.txt` file may be left there. Names starting with `.` are ignored.

The check sees only the result, not what was typed, so moving the files one at a time passes too. `mv *.txt notes/`, `mv *.txt notes`, `mv -i *.txt notes/` and `cd notes` then `mv ../*.txt .` all pass, in zsh and bash.

Mistakes and their messages: `cat.jpg` moved too ("only the .txt files belong in notes"); `notes/*.txt` (no match, nothing moves); `cp` (the files are still at the top); one file left behind.

The solution lists `shopping.txt` and `jokes.txt` in `.removed`.
