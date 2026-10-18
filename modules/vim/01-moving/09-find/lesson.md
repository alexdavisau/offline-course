+++
key = "find"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "[config]\nname: Ada\nmode: quiet\n"
+++
# Finding a character on a line

## Concept

`f` finds a character on the current line. Press `f` and then the character to look for, and the cursor jumps forward onto the next one.

- `t` is the same, but stops just **before** the character (think "till").
- `F` and `T` search backwards.
- `;` repeats the last search, and `,` repeats it the other way.

They're motions, so `d` works with them too. `dt.` deletes up to the next full stop.

`D` is a shortcut for `d$`: it deletes from the cursor to the end of the line.

## Example

The line `a-b-c-d`, with the cursor on the `a`:

| You press | Cursor lands on |
|---|---|
| `f-` | the first `-` |
| `;` | the second `-` |
| `,` | back on the first `-` |
| `tc` | the `-` just before `c` |

## Try it

Line 2 of `practice.txt` reads `name: Ada, role: engineer, city: Sydney`. Make it read `name: Ada` by deleting from the first comma to the end of the line. Use `f,` to land on the comma, then `D`. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

`f,` searches only the line the cursor is on. Move down to line 2 first.

## Check

Line 2 must read `name: Ada` with nothing after it, and the other lines must not change.
