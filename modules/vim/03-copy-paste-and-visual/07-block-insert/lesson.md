+++
key = "block-insert"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "- apples,\n- pears,\n- plums,\n- figs,\n"
+++
# Typing on every line: I and A in a block

## Concept

In Visual block mode, `I` (capital i) inserts text **before** the block on every line it covers, and `A` appends text **after** it. Type the text, press `Esc`, and Vim copies what you typed onto every line of the block.

While you type, only the first line shows the text. It appears on the others when you press `Esc`.

When the lines have different lengths, press `$` in the block before `A`: the block then reaches the end of each line, and `A` adds the text to every line's end, however long it is.

## Example

A file of three names, and the cursor on the `K` of line 1:

```
Kai
Lena
Max
```

| You press | The file afterwards |
|---|---|
| `Ctrl-v`, `2j`, `I`, type `> `, `Esc` | `> Kai`, `> Lena`, `> Max` |
| `Ctrl-v`, `2j`, `$`, `A`, type ` !`, `Esc` | `> Kai !`, `> Lena !`, `> Max !` |

## Try it

Turn the four fruits in `practice.txt` into a list: put `- ` (a dash and a space) in front of every line, and a comma after every line, so the file reads:

```
- apples,
- pears,
- plums,
- figs,
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Two blocks: one down the first column with `I`, then one with `$` and `A` for the commas. If only the first line changed, check you pressed `Esc` rather than moving away.

## Check

`practice.txt` must be the four lines above (spaces at the end of a line are ignored). The check sees only the saved file, so typing on each line in turn also passes: the block types on all four at once.
