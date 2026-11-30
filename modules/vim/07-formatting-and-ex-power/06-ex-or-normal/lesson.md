+++
key = "ex-or-normal"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = ":g picks the lines that hold the pattern, and :normal runs A! on each of them, once per line. Lines without TODO aren't touched."
+++
# Ex commands and Normal keys together

## Concept

Vim has two ways of giving orders:

- **Normal-mode keys**, such as `dd`, `A` or `>>`, act where the cursor is. They're quick for the line in front of you.
- **Ex commands**, typed after `:`, such as `:s`, `:sort`, `:r` and `:!`, take a **range** of lines. They're the way to change many lines, or lines you can't see, without moving to each one.

They join up. `:normal` (from **Normal keys on many lines: :normal**) runs Normal keys as an Ex command, so it takes a range. `:g` (from **Every matching line: :g**) runs any Ex command on every line that matches a pattern. Put them together and Normal keys run on exactly the lines that match:

```
:g/pattern/normal keys
```

A rule of thumb: for one place, use Normal keys; for "every line that…", reach for an Ex command.

## Example

A file of five lines, two of them starting with `-`:

| You type | What happens |
|---|---|
| `:g/^-/normal >>` | the two `-` lines are shifted right; the other three stay put |
| `:g/^-/s/-/*/` | the same two lines start with `*` instead |

## Try it

Predict the result. A file has six lines:

```
TODO buy milk
call Nan
TODO fix the tap
pay rent
TODO book the vet
water plants
```

You type `:g/TODO/normal A!` and press `Enter`. How many lines end with `!` now?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3 (number words such as "three" pass): the three `TODO` lines. 1 (only the cursor's line) and 6 (every line) fail, with the hint line.
