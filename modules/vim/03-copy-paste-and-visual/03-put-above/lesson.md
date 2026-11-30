+++
key = "put-above"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "1. boil the water\n2. put a tea bag in the cup\n3. pour the water\n4. wait three minutes\n"
+++
# Putting above with P, and moving lines

## Concept

`P` (a capital P) puts the register's text on the other side:

- a line goes in **above** the cursor's line;
- words go in just **before** the cursor.

Together with "`d` is cut" from **What a register is**, `p` and `P` move text. `dd` takes a line out and keeps it; move to where it belongs, then `p` puts it below that line, or `P` above it.

`ddp` is a handy pair: it swaps the cursor's line with the one below it.

## Example

A file of three lines, and the cursor on line 3:

```
lunch
breakfast
dinner
```

`k` then `dd` takes out `breakfast`, and the cursor lands on `dinner`. `k` goes up to `lunch`, and `P` puts `breakfast` above it:

```
breakfast
lunch
dinner
```

## Try it

The steps in `practice.txt` are out of order. Move the lines with `dd`, `p` and `P` so the file reads:

```
1. boil the water
2. put a tea bag in the cup
3. pour the water
4. wait three minutes
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Take out one line at a time with `dd`, and put it straight back where it belongs. If a line lands on the wrong side, `u` takes it back; try the other of `p` and `P`.

## Check

`practice.txt` must be the four lines above, in that order (spaces at the end of a line are ignored). The check sees only the saved file, so any way of moving the lines passes.
