+++
key = "repeat"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "done: buy milk\ndone: call mum\nskip: water plants\ndone: pay rent\n"
+++
# Repeating a change with .

## Concept

`.` (a full stop) repeats your last change: the operator, what it acted on, and any text you typed. After `ciw`, `done`, `Esc`, you can move to another word and press `.` to change that word to `done` as well.

Moving the cursor isn't a change, so `.` ignores your motions and repeats only the change itself.

It works well with text objects. `ciw` changes the whole word wherever the cursor is in it, so you don't need to line the cursor up on the first letter before pressing `.`. It only needs to be somewhere inside the word.

## Example

A file of fruit, with the cursor on the `r` of line 1:

```
red apple
red pear
green grape
```

`ciw`, type `big`, `Esc` makes line 1 `big apple`. The cursor is now on the `g`. Then `j` takes it down into `red` on line 2, and `.` makes that line `big pear`. Line 3 is left alone.

## Try it

In `practice.txt`, change each `todo` to `done`, but leave the `skip` line as it is. Change the first one with `ciw`, then use `j` and `.` for the other two. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

If `.` typed something odd, check the cursor is somewhere inside `todo` before you press it.

## Check

Lines 1, 2 and 4 must start with `done:`, and the `skip` line must not change. The check can't see which keys you pressed, so typing each change out by hand passes too: `.` is there to save you the work.
