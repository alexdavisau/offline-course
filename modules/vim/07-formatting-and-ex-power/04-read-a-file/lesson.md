+++
key = "read-a-file"
work_area = "neovim"
editable = ["letter.txt", "signature.txt"]

[check]
type = "file_equals"
file = "letter.txt"
expected = "Dear Kai,\nThanks for the chairs.\nYours,\nSam Lee\n12 Wattle Street\nsam@example.com\n"
+++
# Pulling in another file: :r

## Concept

`:r` (for *read*) copies the whole of another file into the one you're editing, **below the cursor's line**:

```
:r other.txt
```

The other file isn't opened or changed: its text is copied in, the way `p` puts a yank. It's the quick way to reuse a block you keep in a file of its own, such as a signature, a licence or a standard heading.

A range number in front picks the line to put it below: `:0r other.txt` puts it above line 1, at the very top, and `:$r other.txt` at the very end.

## Example

`list.txt` holds `eggs` and `milk`, and `extras.txt` holds `bread`. With the cursor on `eggs`:

| You type | `list.txt` afterwards |
|---|---|
| `:r extras.txt` | `eggs`, `bread`, `milk` |
| `u`, then `:$r extras.txt` | `eggs`, `milk`, `bread` |

## Try it

`letter.txt` needs signing. Read `signature.txt` in at the end of the letter, below `Yours,`, so `letter.txt` reads:

```
Dear Kai,
Thanks for the chairs.
Yours,
Sam Lee
12 Wattle Street
sam@example.com
```

Leave `signature.txt` as it is. Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`G` takes the cursor to `Yours,`, and `:r signature.txt` puts the signature below it. `:$r signature.txt` works from anywhere.

## Check

`letter.txt` must be the six lines above (spaces at the end of a line are ignored). The check reads only `letter.txt`, so typing the signature also passes.
