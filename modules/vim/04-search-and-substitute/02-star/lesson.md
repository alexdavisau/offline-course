+++
key = "star"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "cost = 12\ntax = cost * 0.1\nprices = [12, 15, 20]\ntotal = cost + tax\nprint(cost, total)\n"
+++
# Searching for the word under the cursor: * and #

## Concept

`*` searches forward for the word the cursor is on, with no typing. `#` does the same backward. After either, `n` and `N` carry on as they do after `/`.

They match the **whole word** only. With the cursor on `cat`, `*` finds `cat` but skips `cats` and `concatenate`, because those are longer words. (`/` finds `cat` inside them too.)

That makes `*` a good partner for `.` (from **Repeating a change with .**). Change one word, then `n` to the next one and `.` to change it the same way. To skip one, press `n` again without `.`.

## Example

A file where `size` appears three times, plus `sizes`, and the cursor on the first `size`:

| You press | What happens |
|---|---|
| `*` | the cursor jumps to the next `size`, skipping `sizes` |
| `ciw`, type `width`, `Esc` | that `size` becomes `width` |
| `n` then `.` | the next `size` becomes `width` too |

## Try it

In `practice.txt`, rename the word `price` to `cost` on every line where it appears on its own. Leave `prices` as it is. Use `*` to find each one, and `ciw` and `.` to change them.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Put the cursor on the first `price` and press `*` once, to set up the search. Then `ciw` and `n` and `.` for each of the others. `*` itself skipped `prices`, so `n` does too.

## Check

`practice.txt` must read with every whole word `price` changed to `cost`, and `prices` unchanged (spaces at the end of a line are ignored). The check sees only the saved file, so moving to each word another way also passes.
