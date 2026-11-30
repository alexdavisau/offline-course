+++
key = "matching-pair"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Bring snacks to the party.\nsettings = {}\n"
+++
# The matching bracket: %

## Concept

`%` jumps between a bracket and its **partner**: from `(` to the `)` that closes it, and back again. It works with `()`, `[]` and `{}`, and it knows about brackets inside brackets, so from the outer `(` it skips past any inner pair to the outer `)`.

If the cursor isn't on a bracket, `%` first looks along the line for the next one, then jumps to its partner.

As a motion after an operator, `%` covers everything from one bracket to its partner, both included: `d%` deletes a whole bracketed part, however long, even across lines. `%` is also a jump, so `Ctrl-o` comes back from it.

## Example

The line `total = (price * (1 + tax)) + fee`, with the cursor on the first `(`:

| You press | What happens |
|---|---|
| `%` | the cursor goes to the `)` just before ` + fee`, the outer one's partner |
| `%` | back to the first `(` |
| `d%` | `(price * (1 + tax))` is deleted: `total =  + fee` |

## Try it

Delete the bracketed parts of `practice.txt` with `%`, so the file reads:

```
Bring snacks to the party.
settings = {}
```

On line 1 the note in brackets goes, with one of the two spaces either side of it. On line 2 the braces stay, but everything between them goes.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Line 1: `f(`, then `d%`, then `x` for the extra space. Line 2 keeps its braces, so stand on the `{`, jump with `%`, and delete what's between: `di{` (from **Quotes and brackets**) does it in one go too.

## Check

`practice.txt` must be the two lines above (spaces at the end of a line are ignored). The check sees only the saved file, so `di(`, `da(` and Visual mode with `%` also pass.
