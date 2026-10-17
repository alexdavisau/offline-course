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

Each line you type is a **command**. Its first word says what to do. Any words after it are **arguments**: they say what to do it to. Spaces separate the words.

Before you type, the terminal shows a **prompt**, often ending in `$` or `%`. It's the computer saying "ready". You don't type it. In this course, lines that start with `$` show a prompt, then what was typed after it.

A few lessons from now, a real terminal opens in the work area, and you type the commands yourself.

## Example

```
$ ls photos music
```

The prompt is `$`. The command is `ls`, and it has **2** arguments: `photos` and `music`. You don't need to know what `ls` does yet to count them.

## Try it

Here is a line someone typed. You don't need to know what it does.

```
$ zip photos.txt notes.txt backup
```

How many arguments does it have? Type the number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: `zip` is the command, and `photos.txt`, `notes.txt` and `backup` are its arguments. `4` counts the command as well; `1` or `zip` names the command.
