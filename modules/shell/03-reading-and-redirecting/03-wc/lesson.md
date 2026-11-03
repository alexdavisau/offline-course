+++
key = "wc"
revision = 1
work_area = "terminal"
editable = ["logs/access.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# wc: counting lines, words and bytes

## Concept

`wc` ("word count") counts what's in a file. Its options choose what to count:

- `wc -l` counts **lines**;
- `wc -w` counts **words** (anything between spaces);
- `wc -c` counts **bytes**, the units a file's size is measured in. An English letter is one byte, but an accented letter or an emoji takes more, so this isn't a count of characters.

It prints the count, then the file's name. With no option, it prints all three counts: lines, words, bytes.

On a Mac the number comes after some spaces, so it lines up in a column. That's only layout: the number is the same.

## Example

```
$ wc -l guests.txt
12 guests.txt
$ wc guests.txt
12 24 151 guests.txt
```

`guests.txt` has 12 lines, 24 words and 151 bytes. Your prompt and paths will look different.

## Try it

How big is the tracking site's log? Count the **lines** in `logs/access.log`, and save `wc`'s output in a new file, `count.txt`.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

The option that counts lines is the letter l, for lines, not the number one.

## Check

The first whole number in `count.txt` must be the log's line count, 30 (written into the check). The name after it, and the Mac's spaces before it, don't matter, so plain `wc` (lines first) passes too.

Mistakes and their messages: `wc -w` and `wc -c` (a different first number, with a note on what was counted); no number at all.
