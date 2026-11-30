+++
key = "record-a-macro"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "\"kai\",\n\"lena\",\n\"max\",\n\"nell\",\n"
+++
# Recording and playing a macro

## Concept

**What a macro is** showed `qa`, `q` and `@a`. Writing a good one comes down to three habits:

1. **Start from a fixed place.** Begin with a key that puts the cursor somewhere certain, such as `0` (the start of the line) or `I` (insert at the start), so the macro works wherever the cursor was left.
2. **Move with keys that find things,** such as `f`, `w`, `$` or `/`, rather than counting characters. The next line won't be the same length.
3. **End ready for the next run,** usually with `j` on the next line.

If the recording goes wrong, press `q` to stop, `u` until the line is back, and record again: a new recording into `a` replaces the old one.

## Example

A file of three numbers, with the cursor somewhere on line 1:

```
3
14
159
```

| You press | What happens |
|---|---|
| `qa` | recording starts |
| `I`, type `(`, `Esc`, `A`, type `)`, `Esc`, `j` | line 1 becomes `(3)`; the cursor goes to line 2 |
| `q` | recording stops |
| `@a` then `@a` | lines 2 and 3 become `(14)` and `(159)` |

## Try it

Turn the four names in `practice.txt` into a quoted list: each name in double quotes, followed by a comma. Record a macro on line 1, then play it on the other three, so the file reads:

```
"kai",
"lena",
"max",
"nell",
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`I` and `A` work wherever the cursor is on the line, so a macro that starts with them doesn't care how long the name is. Finish the recording with `j` before `q`.

## Check

`practice.txt` must be the four lines above (spaces at the end of a line are ignored). The check sees only the saved file, so typing each line also passes: the macro is there so you type the change once.
