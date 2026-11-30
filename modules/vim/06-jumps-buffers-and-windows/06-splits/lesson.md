+++
key = "splits"
work_area = "neovim"
editable = ["recipe.txt", "shopping.txt"]

[check]
type = "file_equals"
file = "shopping.txt"
expected = "shopping\nbread\nmilk\n1 pumpkin\n2 onions\n1 litre of stock\n"
+++
# Two files side by side: splits

## Concept

A **split** divides the screen into two windows, so you can see two buffers at once, or two parts of one.

- `:sp file` (*split*) opens `file` in a new window **above** the one you're in;
- `:vs file` (*vertical split*) opens it in a new window **beside** it;
- with no file name, both split the buffer you're already in.

`Ctrl-w` (hold `Ctrl` and press `w`) starts every window command. Let go, then press one more key:

| Keys | What they do |
|---|---|
| `Ctrl-w` `w` | go to the next window |
| `Ctrl-w` `h`, `j`, `k` or `l` | go to the window left, below, above or right |
| `Ctrl-w` `q` | close this window (the buffer stays) |

There's one register for all windows, so a line yanked in one window can be put in another.

## Example

Neovim was started on `week.txt`:

| You type | What happens |
|---|---|
| `:vs month.txt` | `month.txt` opens beside `week.txt`, and the cursor is in it |
| `yy` | its first line is yanked |
| `Ctrl-w` `w` | the cursor goes over to `week.txt` |
| `p` | the line goes in there |
| `:wqa` | both are saved, and Neovim quits |

## Try it

The shopping list needs the soup's ingredients. Open `shopping.txt` in a split beside `recipe.txt`, yank the three ingredient lines from the recipe, and put them at the end of the shopping list, so `shopping.txt` reads:

```
shopping
bread
milk
1 pumpkin
2 onions
1 litre of stock
```

Leave `recipe.txt` as it is. Save and quit with `:wqa`, then press **Check**. Press **Reset** to start again.

## Hint

`:vs shopping.txt` puts the cursor in the shopping list: `Ctrl-w` `w` takes it back to the recipe, where `2j` then `3yy` yanks the ingredients. Then `Ctrl-w` `w`, `G` and `p`.

## Check

`shopping.txt` must be its three lines plus the three ingredient lines, in order (spaces at the end of a line are ignored). The check reads only `shopping.txt`, so `:e` and `:b` with one window also pass: the split lets you see both while you work.
