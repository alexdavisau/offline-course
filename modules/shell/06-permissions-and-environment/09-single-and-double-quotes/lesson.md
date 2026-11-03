+++
key = "single-and-double-quotes"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''((it\s+)?prints\s+)?Hi \$NAME'''
hint = "single quotes keep every character exactly as typed, $ included."
+++
# Single and double quotes

## Concept

You've put patterns in single quotes since **Pipes and filters**. Quotes do two jobs, and the two kinds differ in one way.

Both kinds keep spaces together, so `'two words'` and `"two words"` each reach a command as one argument.

- **Double quotes** still replace `$NAME` with the variable's value: `"$HOME/notes"` becomes your home folder's path, then `/notes`.
- **Single quotes** keep everything exactly as typed: `$`, `*`, `#` and the rest are just characters.

So use double quotes when you want a variable's value inside, and single quotes when you want the text exactly as written, such as a pattern, or a line you're saving into a file for later.

## Example

```
$ NAME=Mia
$ echo "Hi $NAME"
Hi Mia
```

The double quotes let the shell put Mia's name in. Your prompt will look different.

## Try it

You type:

```
$ NAME=Ben
$ echo 'Hi $NAME'
```

What does `echo` print? Type it exactly, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `Hi $NAME`, exactly as typed between the quotes: single quotes don't replace the variable. `Hi Ben` is what double quotes would print.
