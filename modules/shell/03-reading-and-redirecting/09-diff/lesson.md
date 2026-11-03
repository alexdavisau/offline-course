+++
key = "diff"
revision = 1
work_area = "terminal"
editable = ["config/sshd_config.baseline", "config/sshd_config"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Comparing two files: diff

## Concept

`diff` compares two files line by line and prints only the lines that differ:

```
$ diff old.txt new.txt
```

- a line starting `<` is from the **first** file;
- a line starting `>` is from the **second**;
- a line such as `3c3` says where: line 3 of the first file was **c**hanged into line 3 of the second (`a` means added, `d` deleted), and `---` separates the two sides.

If the files are the same, `diff` prints nothing at all.

Comparing a file with a saved **baseline**, a copy kept from when it was known to be right, is how you spot changes nobody wrote down.

## Example

```
$ diff rota-june.txt rota-july.txt
2c2
< Tuesday: Priya
---
> Tuesday: Sam
```

Only Tuesday changed: Priya in June, Sam in July. Your prompt and paths will look different.

## Try it

`config/sshd_config` holds the settings for logging in to Larkspur's tracking server from another computer. `config/sshd_config.baseline` is the copy Tom saved when the server was set up. Two settings have changed since.

Save `diff`'s output, comparing the baseline (first) with the current file (second), in a new file, `changes.txt`. Then read it: which two settings changed?

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Give `diff` both paths, each with `config/` in front, then `>` and the new file.

## Check

`changes.txt` must show both changed settings (`PermitRootLogin` and `PasswordAuthentication`) from each side, marked `<` and `>`, or `-` and `+` as `diff -u` writes them, in either argument order. `diff -u`'s header lines (`---`, `+++`, `@@`) are ignored, because GNU and BSD print their dates differently.

Mistakes and their messages: `changes.txt` empty (the same file named twice); one side only (a copy of one file); a file that isn't `diff`'s output.
