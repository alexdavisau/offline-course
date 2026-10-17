+++
key = "what-is-the-terminal"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "the first word is the command; only the words after it are arguments."
+++
# What the terminal is

## Concept

The **terminal** is a text window for giving the computer instructions. You type a line, press Enter, and the computer prints its reply underneath.

Spaces split a line into words. The first word of the line is the **command** (what to do); any words after it are **arguments** (what to do it to).

Before you type, the terminal shows a **prompt**, ending in `$`. It's the computer saying "ready", and you don't type it. In this course, a line that starts with `$` shows the prompt, then what was typed after it.

A few lessons from now, a real terminal opens in the work area, and you type the commands yourself.

## Example

```
$ ls photos music
```

The prompt is `$`, so the typed line is `ls photos music`. Its first word, `ls`, is the command, and the **2** words after it, `photos` and `music`, are its arguments. You don't need to know what `ls` does yet to count them.

## Try it

Here is a line someone typed. You don't need to know what it does.

```
$ zip photos.txt notes.txt backup
```

How many arguments does it have? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: the first word, `zip`, is the command, and the three words after it, `photos.txt`, `notes.txt` and `backup`, are its arguments. `4` counts the command as an argument too; `1` or `zip` answers with the command.
