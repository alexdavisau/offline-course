+++
key = "visual-block"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "milk\nbread\neggs\ntea\noats\n"
+++
# Selecting a block with Ctrl-v

## Concept

`Ctrl-v` (hold `Ctrl` and press `v`) starts **Visual block mode**. It selects a rectangle: the same columns on every line it covers. `j` and `k` make the block taller, and `l`, `h`, `w` or `e` make it wider.

It's made for text in columns. `d` deletes the rectangle from every line at once, and `y` yanks it.

The bottom line shows `-- VISUAL BLOCK --` while you're in it.

Some terminals use `Ctrl-v` to paste. If it pastes instead of selecting, `Ctrl-q` does the same job in Neovim.

## Example

A file of scores, and the cursor on the `1` of line 1:

```
1) Kai
2) Lena
3) Max
```

| You press | What happens |
|---|---|
| `Ctrl-v` | Visual block mode starts on the `1` |
| `2j` then `2l` | the block covers `1) `, `2) ` and `3) ` |
| `d` | the block is deleted from all three lines |

The file afterwards:

```
Kai
Lena
Max
```

## Try it

`practice.txt` is a shopping list with tick boxes. Delete the boxes from every line with one block, so the file reads:

```
milk
bread
eggs
tea
oats
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Start the block on the `[` of line 1. Make it four lines taller with `4j`, then wide enough to cover `[x] ` and its space, and check the highlight before pressing `d`.

## Check

`practice.txt` must be the five lines above (spaces at the end of a line are ignored). The check sees only the saved file, so deleting the boxes line by line also passes: the block does them all at once.
