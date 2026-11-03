+++
key = "what-is-a-script"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "the shebang and lines starting with # are never printed."
+++
# What a script is

## Concept

A **script** is a text file of commands. Running it runs them one after another, top to bottom, exactly as if you'd typed each one at the prompt.

The first line names the program that runs the file. It starts with `#!`, so it's called the **shebang** ("hash-bang"):

```
#!/usr/bin/env bash
```

`/usr/bin/env bash` means "find `bash` on `PATH` and run it", which works wherever bash is installed. The scripts in this course are bash scripts.

Every other line starting with `#` is a **comment**: a note for people, which the shell skips. Putting `#` in front of a command is a quick way to switch it off without deleting it.

## Example

```
#!/usr/bin/env bash
# open the library
echo 'Doors open'
echo 'Returns desk open'
```

This 4-line script prints **2** lines: `Doors open` and `Returns desk open`. The shebang and the comment print nothing.

## Try it

How many lines does this script print?

```
#!/usr/bin/env bash
# the night shift's check-in
echo 'Night shift report'
echo 'Scanners online'
# echo 'Trucks loaded'
echo 'All depots reporting'
```

Type the number (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: the three `echo` lines that aren't comments. The shebang, the comment and the switched-off `echo` print nothing. 4 counts the switched-off line, and 6 counts every line.
