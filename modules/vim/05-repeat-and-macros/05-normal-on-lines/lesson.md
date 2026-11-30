+++
key = "normal-on-lines"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "// settings\nlet width = 640;\nlet height = 480;\nlet title = \"Snaps\";\nlet dark = true;\nlet zoom = 2;\n"
+++
# Normal keys on many lines: :normal

## Concept

`:normal` runs Normal-mode keys as an Ex command. With a range (from **Choosing the lines: ranges**) in front, it runs them once on **each** line of the range, starting from the beginning of that line:

```
:2,6normal A.
```

That is `A`, then `.`, on every line from 2 to 6: a full stop at the end of each. You don't type `Esc` at the end: `:normal` finishes Insert mode for you.

It plays macros too. `:%normal @a` plays register `a` on every line of the file, and `:'<,'>normal @a` on the lines selected with `V`. Each run starts on its own line, so the macro doesn't need to end with `j`, and a run that fails stops only that line.

## Example

A file of four lines, `red`, `green`, `blue` and `pink`:

| You type | The file afterwards |
|---|---|
| `:%normal I* ` | `* red`, `* green`, `* blue`, `* pink` |
| `:2,3normal A!` | `* green!` and `* blue!`; lines 1 and 4 unchanged |

## Try it

Every setting in `practice.txt` needs a `;` at the end, but the `// settings` heading on line 1 doesn't. Add them with one `:normal` and a range, so the file reads:

```
// settings
let width = 640;
let height = 480;
let title = "Snaps";
let dark = true;
let zoom = 2;
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

The settings are lines 2 to 6, or `2,$` (line 2 to the last). Selecting them with `V` and pressing `:` fills the range in for you.

## Check

`practice.txt` must be the six lines above (spaces at the end of a line are ignored). The check sees only the saved file, so a macro, a block with `$` and `A`, or typing also pass.
