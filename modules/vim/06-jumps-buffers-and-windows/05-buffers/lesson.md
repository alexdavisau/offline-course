+++
key = "buffers"
work_area = "neovim"
editable = ["notes.txt", "todo.txt"]

[check]
type = "file_equals"
file = "todo.txt"
expected = "todo\n- book the hall\n- write the invitations\n- buy stamps\n"
+++
# Opening another file: :e, :ls and :b

## Concept

One Neovim can edit several files. `:e` (for *edit*) opens another file in the window you're in:

```
:e other.txt
```

The file you left stays loaded as a hidden buffer (from **Buffers, windows and tabs**). Save it with `:w` first: Neovim refuses to leave a buffer with unsaved changes unless you do.

To get back:

- `:ls` lists the buffers, each with its number;
- `:b` and a number, such as `:b1`, shows that buffer in the window;
- `:b` and part of the name works too: `:b notes`;
- `Ctrl-^` (on most keyboards `Ctrl-6`) swaps back to the buffer you were last in.

`:wqa` saves every changed buffer and quits, all at once.

## Example

Neovim was started on `week.txt`:

| You type | What happens |
|---|---|
| `:e month.txt` | `month.txt` fills the window; `week.txt` is hidden |
| (edit it) then `:w` | `month.txt` is saved |
| `:ls` | lists `1 h "week.txt"` and `2 %a "month.txt"` |
| `:b1` | `week.txt` is back in the window |

## Try it

The meeting notes in `notes.txt` say stamps are needed. Open `todo.txt` with `:e`, add a last line reading `- buy stamps`, save it, then go back to `notes.txt` with `:b`. Leave `notes.txt` as it is.

Quit with `:q` (or `:wqa`), then press **Check**. Press **Reset** to start again.

## Hint

`:e todo.txt`, then `G` and `o` to start a new last line. Save with `:w` before `:b1`, or Neovim says `E37: No write since last change`.

## Check

`todo.txt` must be its three lines plus `- buy stamps` as the last line (spaces at the end of a line are ignored). The check reads only `todo.txt`, so how you got there doesn't matter.
