+++
key = "sort"
revision = 1
work_area = "terminal"
editable = ["maxtemps.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# sort: putting lines in order

## Concept

`sort` prints a file's lines in order. By default it compares them as **text**, character by character, as a dictionary does. That's fine for words, and wrong for numbers: `10` comes before `9`, because the character `1` comes before `9`.

Two options fix that:

- `-n` sorts as **numbers**, so 9 comes before 10;
- `-r` **reverses** the order, biggest or last first.

Options can be written together: `sort -rn` is `-r` and `-n`.

## Example

`ages.txt` holds 8, 41 and 12:

```
$ sort ages.txt
12
41
8
$ sort -n ages.txt
8
12
41
```

Your prompt and paths will look different.

## Try it

`maxtemps.txt` holds the highest temperature at the Sydney depot on each of ten days, a whole number per line. Save them **highest first** in a new file, `hottest.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

You need two options: one to compare as numbers, one to put the biggest first.

## Check

`hottest.txt` must hold the ten numbers in numeric order, highest first (written into the check). Spaces before a number don't matter.

Mistakes and their messages: text order (`9` before the bigger numbers: "add -n"); lowest first ("add -r"); numbers missing.
