+++
key = "change-next-match"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Meeting: Tuesday 10am\nBring the Tuesday report\nMonday Club news\nLunch: Tuesday 1pm\n"
+++
# Change, then repeat on the next match: cgn

## Concept

`gn` is a text object that means "the next match of the last search". So after a search, `cgn` jumps to the next match and changes it: type the new text, then `Esc`.

The good part comes with `.`. Repeating `cgn` finds the **next** match and changes it too, in one key. With `*` and `ciw` (from **Searching for the word under the cursor: * and #**) you pressed `n` and then `.` for each one; with `cgn` it's only `.`.

To skip a match you want to keep, step over it with `n` twice: the first `n` lands on it, and the second moves on to the match after it. Then carry on with `.`, which changes the match the cursor is on.

`cgn` works with any search, `/` or `*`, so it can change text that isn't a whole word.

## Example

A file of four lines, `sky: blue`, `sea: blue`, `moon: blue` and `door: blue`, with the cursor at the start of line 1:

| You press | What happens |
|---|---|
| `/blue` then `Enter` | the cursor goes to the first `blue` |
| `cgn`, type `green`, `Esc` | it becomes `green` |
| `.` | the second `blue` becomes `green` |
| `n` then `n` | the cursor lands on the third `blue`, then moves past it to the fourth |
| `.` | the fourth `blue` becomes `green`; the third stays `blue` |

## Try it

The meetings in `practice.txt` move from Monday to Tuesday, but the `Monday Club` keeps its name. Change the other three `Monday`s to `Tuesday` with `/`, `cgn` and `.`, stepping over the club with `n`, so the file reads:

```
Meeting: Tuesday 10am
Bring the Tuesday report
Monday Club news
Lunch: Tuesday 1pm
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Search with `/Monday` and `Enter` first: `cgn` needs a search to work from. After the second change, `n` lands on the club and a second `n` moves past it; if `.` changed the club, `u` takes it back.

## Check

`practice.txt` must be the four lines above (spaces at the end of a line are ignored). The check sees only the saved file, so `*`, `ciw`, `n` and `.`, or `:%s` with the `c` flag, also pass.
