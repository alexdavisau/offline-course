+++
key = "path"
revision = 1
work_area = "terminal"
editable = ["bin/depot-status"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# PATH: where commands are found

## Concept

When you type a command's name, such as `ls`, the shell looks for a program file of that name in the folders listed in the variable `PATH`, separated by `:`, in order, and runs the first one it finds. `command -v` shows which file that is:

```
$ command -v ls
/bin/ls
```

To run your own programs by name, the file must be executable (`chmod u+x`), and its folder must be on `PATH`. Put the folder in front of the list and export it:

```
$ export PATH="$PWD/tools:$PATH"
```

`$PWD` holds your working folder's full path, the one `pwd` prints, so this adds `tools` in it as a full path.

Never put `.` or a relative folder such as `tools` on `PATH`: they mean different places as you move around, so a program someone planted in a folder you `cd` into could run instead of the real one.

## Example

```
$ export PATH="$PWD/scripts:$PATH"
$ command -v open-library
/home/sam/club/scripts/open-library
```

Your prompt and paths will look different.

## Try it

Your work folder holds `bin/depot-status`, a small program. In your work folder:

1. Make `bin/depot-status` so that only you may run it: execute for you, and not for the group or others.
2. Put `bin` on `PATH`, as a full path.
3. Save what `command -v depot-status` prints in a new file, `where.txt`.
4. Run `depot-status` by name, and save what it prints in a new file, `status.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

If `where.txt` holds `bin/depot-status` with no `/` in front, `PATH` holds a relative folder: build the full path from `$PWD`.

## Check

- `bin/depot-status` is executable for its owner, and not for the group or others.
- `where.txt` holds one line that starts with `/` and ends with `/bin/depot-status`. Your folder's path is different for everyone, so only its ending is compared.
- `status.txt` holds the line `depot-status` prints (written into the check).

Mistakes and their messages: not executable; executable for the group or others too (`chmod +x`, or a starter that began as `-rwxr-xr-x`); a relative folder on `PATH` ("where.txt doesn't start with /"); `where.txt` empty (not found); `status.txt` missing or different. If every file shows `-rwxrwxrwx`, the message points to the Windows steps in **chmod: changing permissions**.
