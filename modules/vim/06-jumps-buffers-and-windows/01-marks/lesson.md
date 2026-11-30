+++
key = "marks"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Party plan\ndrinks: juice, soda, water\nSaturday from 2pm\nBring a chair\nGames in the back yard\nMusic: Kai's speaker\nFood: sausages, salad, bread\nDessert: pavlova\nCups and plates from the shop\nClean up by 8pm\nAsk the neighbours along\n"
+++
# Bookmarks in a file: marks

## Concept

A **mark** is a bookmark on a place in the file. `m` followed by a letter sets one at the cursor: `ma` sets mark `a`. Then, from anywhere in the file:

- `'a` (a straight quote, then the letter) jumps back to that **line**;
- `` `a `` (a backtick, then the letter) jumps back to the exact **character**.

Marks stay put while you move around and edit, so you can go off to the far end of a file, do something there, and come straight back without counting lines or searching.

A mark works with an operator too: `d'a` deletes from the cursor's line to mark `a`'s line, and `y'a` yanks them.

## Example

A long file, with the cursor on line 3:

| You press | What happens |
|---|---|
| `ma` | mark `a` is set on line 3 |
| `G` | the cursor goes to the last line |
| `yy` | the last line is yanked |
| `'a` | the cursor goes back to line 3 |
| `p` | the yanked line goes in below line 3 |

## Try it

The drinks list in `practice.txt` ended up on the last line. Move it up to where the `(drinks go here)` placeholder is, and delete the placeholder, so the file reads:

```
Party plan
drinks: juice, soda, water
Saturday from 2pm
Bring a chair
Games in the back yard
Music: Kai's speaker
Food: sausages, salad, bread
Dessert: pavlova
Cups and plates from the shop
Clean up by 8pm
Ask the neighbours along
```

Use a mark to get back to the placeholder. Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`j` then `ma` on the placeholder, `G` and `dd` to cut the drinks line, `'a` to come back, `p` to put it below, then delete the placeholder.

## Check

`practice.txt` must read with the drinks line on line 2, the placeholder gone and every other line unchanged (spaces at the end of a line are ignored). The check sees only the saved file, so `gg` or `/` to get back also pass: the mark is there so you never have to look for the place again.
