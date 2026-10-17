+++
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "[config]\nname: Ada\nmode: quiet\n"
+++
# Find on a line

## Assignment

`f,` jumps forward to the next comma on the line, and `t,` stops just before it. `F` and `T` search backwards. `;` repeats the last search and `,` repeats it the other way. `D` deletes from the cursor to the end of the line.

On line 2, delete everything from the first comma onwards. Go to line 2, press `f,` to land on the comma, then `D`.

Keys in this lesson: `f`, `t`, `F`, `;`, `,`, `D`.

When you are done, save and quit with `:wq`. If you get into a mess, press Reset to start the lesson over.

## Check

Line 2 must read `name: Ada`. The other lines must not change.
