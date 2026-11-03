+++
key = "script-arguments"
revision = 1
work_area = "editor"
editable = ["greet.sh"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/greet.sh\" Tom Sydney"]
+++
# Arguments: $1, $2 and $#

## Concept

The words typed after a script's name are its **arguments**. Inside the script they arrive as numbered variables:

- `$1` is the first argument, `$2` the second, and so on;
- `$#` is how many arguments there are.

So for `bash order.sh tea 2`, `$1` is `tea`, `$2` is `2` and `$#` is `2`.

An argument with a space in it is quoted when the script is run: `bash order.sh 'iced tea' 2` still gives `$#` = 2, with `$1` = `iced tea`. A missing argument is empty.

## Example

```
#!/usr/bin/env bash
echo "Book: $1, borrowed by $2"
echo "($# arguments)"
```

`bash loan.sh Dune Mia` prints:

```
Book: Dune, borrowed by Mia
(2 arguments)
```

## Try it

Make `greet.sh` print one line from its arguments, a name and a depot. `bash greet.sh Tom Sydney` must print:

```
Hello Tom, from Sydney (2 arguments)
```

Use `$1`, `$2` and `$#`, so other names, depots and counts work too. **Run** runs `bash greet.sh Tom Sydney`. Press **Check** when it's right. Press **Reset** to go back to the starting file.

## Hint

If the check says the count is wrong, print `$#` rather than typing `2`.

## Check

The check runs a copy of `greet.sh` with `bash` twice: with `Nina Hobart`, which must print `Hello Nina, from Hobart (2 arguments)`, and with `Ben Darwin late`, which must print `Hello Ben, from Darwin (3 arguments)`.

Mistakes and their messages: `2` typed in for `$#`; `Tom` or `Sydney` typed in; `$1` and `$2` swapped; another wording.
