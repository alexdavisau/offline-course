+++
key = "search"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Club newsletter\nWelcome back, everyone.\nThe pool opens at 6 on weekdays.\nSwimming lessons start next month.\nBring your own towel and lock.\nThe cafe now sells soup.\nParking is free after 5.\nLockers are on the left of the entrance.\nNew members get one free class.\nThe sauna is closed for repairs.\nSee you in the water.\n"
+++
# Searching with / and ?

## Concept

`/` searches forward through the file. Type `/`, then the text you're looking for, then `Enter`: the cursor jumps to the next place it appears. The text you type shows on the bottom line as you type it.

- `n` jumps to the **next** match, in the same direction.
- `N` (a capital N) jumps the other way, to the previous one.
- `?` searches **backward** instead, from the cursor towards the top. After a `?` search, `n` keeps going backward.

When the search reaches the end of the file, it carries on from the top, and the bottom line says `search hit BOTTOM, continuing at TOP`.

Searching is the quickest way to reach a line you can see in your head but not on the screen.

## Example

A long file with the word `parking` on lines 12 and 40, and the cursor on line 1:

| You press | Where the cursor goes |
|---|---|
| `/parking` then `Enter` | the `p` of `parking` on line 12 |
| `n` | line 40 |
| `n` | back round to line 12 |
| `N` | line 40 again |

## Try it

`practice.txt` is a newsletter with two notes left in it, each starting with `DRAFT`. Find them with `/` and delete each line with `dd`, so only the newsletter is left.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`/DRAFT`, `Enter`, `dd`, then `n` finds the next one. Capitals matter: `/draft` finds nothing here.

## Check

`practice.txt` must be the newsletter with both `DRAFT` lines gone and every other line unchanged (spaces at the end of a line are ignored). The check sees only the saved file, so moving with `j` and counts also passes: `/` is there so you don't have to count.
