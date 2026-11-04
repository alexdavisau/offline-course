+++
key = "exit-codes"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """
There's no file called `none.txt`. What does this line print?

```
[ -f none.txt ] && echo yes || echo no
```"""
hint = "the test fails, so && skips its command and || runs its own."

[[check.items.options]]
text = "`yes`"
why = "`echo yes` runs only if the test succeeds, and there's no such file."

[[check.items.options]]
text = "`no`"
correct = true
why = "The test fails, so `&&` skips `echo yes`, and `||` runs `echo no`."

[[check.items.options]]
text = "nothing"
why = "`||` runs its command because the test before it failed."
+++
# Exit codes

## Concept

Every command ends with an **exit code**, a number: **0** means it worked, anything else means it failed. `$?` holds the last command's code:

```
$ [ -f nowhere.txt ]
$ echo $?
1
```

The test prints nothing: its exit code is its answer.

Two operators chain commands by exit code:

- `a && b` runs `b` only if `a` succeeded;
- `a || b` runs `b` only if `a` failed.

A script ends with the code of its last command, or with the one you give `exit`: `exit 1` stops it there, as a failure. An error message goes to standard error, with `>&2` after the `echo`: `echo 'no such file' >&2`.

## Example

There **is** a file called `rota.txt`:

```
$ [ -f rota.txt ] && echo yes || echo no
yes
```

Your prompt will look different.

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (b): `no`. The test fails (exit code 1), so `&&` skips `echo yes` and `||` runs `echo no`.
