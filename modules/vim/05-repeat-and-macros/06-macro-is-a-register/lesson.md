+++
key = "macro-is-a-register"
work_area = "answer"

[check]
type = "answer"
expected = '''["'`]?ddj["'`]?'''
match = "regex"
hint = "a recording saves the keys you pressed as plain text in the register, in order. \"ap puts that text, the way p puts anything you yanked."
+++
# A macro is just a register

## Concept

`qa` saves your keys into register `a`, the same register `"ay` would yank into. A register holds text, so a macro **is** text: the keys, written out in order.

You can see it. `:registers a` (or `:reg a`) lists what register `a` holds. `"ap` puts it into the file, like any yanked text: a `"` and a register's letter before `p` or `y` name the register to use.

That means a macro can be fixed without recording it again. Put it on a line with `"ap`, edit the keys there, then yank the line back into the register with `"ay$`. `@a` plays the new version.

It works the other way too: yank some text into a register, and `@` plays it as keys.

## Example

You record `qa`, then press `x`, `w`, then `q`. On an empty line, `"ap` puts:

```
xw
```

Change it to `xxw` and press `0"ay$`: register `a` now deletes two characters before moving on.

## Try it

Predict the result. You record a macro with `qa`, then press `dd`, then `j`, then `q`. Then you move to an empty line and press `"ap`. What text appears on that line?

Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `ddj`, the three keys recorded, in order. Quotes around it are fine. `dd` (leaving out the move), `qaddjq` (the `q` keys aren't recorded) and a line of the file fail, with the hint line.
