+++
key = "what-is-xargs"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "xargs turns each name it reads into one argument."
+++
# xargs: lines into arguments

## Concept

A pipe feeds a command's **input**. But commands such as `rm` and `cp` don't read their input: they take file names as **arguments**, the words after the command.

`xargs` bridges the gap. It reads words from its input and runs a command with those words added as arguments:

```
$ find shed -name '*.log' | xargs rm
```

If `find` prints two paths, `xargs` runs `rm` with those two paths after it, just as if you had typed them. One command, however many files `find` found.

## Example

`find` prints `a.log` and `b.log`. Piped into `xargs rm`, they become `rm a.log b.log`: `rm` gets **2** arguments.

## Try it

`find` prints three names, one per line:

```
x.tmp
y.tmp
z.tmp
```

Piped into `xargs rm`, how many arguments does `rm` get? Type the number (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: one argument per name.
