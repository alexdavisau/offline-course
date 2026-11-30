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

The file you left stays loaded as a hidden buffer (from **Buffers, windows and tabs**), unsaved changes and all. (Classic Vim refuses to leave unsaved changes unless `:set hidden` is on; Neovim has it on from the start.)

`:ls` lists the buffers by number, with flags:

| Flag | Means |
|---|---|
| `%a` | the one in this window |
| `#` | the one you were in before |
| `h` | hidden: loaded, in no window |
| `+` | has **unsaved changes** |

`:b1` shows buffer 1 in the window, `:b notes` the one whose name holds `notes`, and `Ctrl-^` (often `Ctrl-6`) swaps back to the last one.

A hidden change isn't saved until you save it: `:wa` saves every changed buffer, `:wqa` saves them and quits. While any buffer has a `+`, `:q` and `:qa` warn instead: `E162: No write since last change for buffer "week.txt"`.

## Example

Neovim was started on `week.txt`, and you've added a line to it without saving:

| You type | What happens |
|---|---|
| `:e month.txt` | `month.txt` fills the window; `week.txt` is hidden, its change kept |
| `:ls` | lists `1 #h + "week.txt"` and `2 %a "month.txt"` |
| `:b1` | `week.txt` is back in the window, with its new line |
| `:wa` | `week.txt` is saved, and its `+` goes |

## Try it

The meeting notes in `notes.txt` say stamps are needed. Open `todo.txt` with `:e`, add a last line reading `- buy stamps`, save it, then go back to `notes.txt` with `:b`. Leave `notes.txt` as it is.

Quit with `:q` (if it warns about `todo.txt`, it isn't saved: `:wqa` saves and quits), then press **Check**. Press **Reset** to start again.

## Hint

`:e todo.txt`, then `G` and `o` to start a new last line. Save with `:w` (or `:wa` later): the check reads the saved file, and a `+` next to `todo.txt` in `:ls` means it isn't saved yet.

## Check

`todo.txt` must be its three lines plus `- buy stamps` as the last line (spaces at the end of a line are ignored). The check reads only `todo.txt`, so how you got there doesn't matter.
