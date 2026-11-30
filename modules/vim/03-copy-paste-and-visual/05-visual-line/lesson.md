+++
key = "visual-line"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Ingredients\nflour\nsugar\neggs\nbutter\nMethod\nmix\nbake\n"
+++
# Selecting whole lines with V

## Concept

`V` (a capital V) starts **Visual line mode**: it selects whole lines, however far along them the cursor is. `j` and `k` add lines to the selection or take them off; moving along a line changes nothing.

Then the same operators act on every selected line:

- `d` cuts the lines (into the register, as `dd` does);
- `y` yanks them;
- `>` indents them, and `<` takes the indent away.

So `V`, `j`, `d`, then a move and `p` moves a block of lines in one go. `p` puts lines below the cursor's line, and `P` above it.

The bottom line shows `-- VISUAL LINE --` while you're in it.

## Example

A file of four lines, and the cursor on line 3:

```
pens
paper
glue
tape
```

| You press | What happens |
|---|---|
| `V` then `j` | `glue` and `tape` are selected |
| `d` | they're cut; the cursor goes up to `paper` |
| `gg` then `P` | they go in above `pens` |

The file afterwards:

```
glue
tape
pens
paper
```

## Try it

In `practice.txt`, `eggs` and `butter` have ended up under the method. Move both lines, together, to just under `sugar`, so the file reads:

```
Ingredients
flour
sugar
eggs
butter
Method
mix
bake
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`G` jumps to the last line, `butter`. Select both lines with `V` and `k`, cut them with `d`, then go to `sugar` and put them below it with `p`.

## Check

`practice.txt` must be the eight lines above (spaces at the end of a line are ignored). The check sees only the saved file, so moving the lines one at a time with `dd` also passes: `V` is there to move them together.
