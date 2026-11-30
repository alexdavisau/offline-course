+++
key = "global"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "milk\napples\npears\nbread\n"
+++
# Every matching line: :g

## Concept

`:g` (for *global*) runs a command on every line that matches a pattern:

```
:g/pattern/command
```

The command is an Ex command, the kind you type after `:`. The most useful is `d`, which deletes the line:

| You type | What it does |
|---|---|
| `:g/^$/d` | deletes every empty line (`^$`: the start, then straight away the end) |
| `:g/TODO/d` | deletes every line holding `TODO` |
| `:v/TODO/d` | the opposite: deletes every line **without** `TODO` |

`:g` finds the lines first, then runs the command on each, so it works on lines spread all through the file. It's one change: `u` puts every deleted line back.

## Example

A log where some lines start with `debug:`:

```
start
debug: x is 3
working
debug: y is 7
done
```

`:g/^debug:/d` leaves:

```
start
working
done
```

## Try it

`practice.txt` is a shopping list with notes in it. Every note is a line starting with `#`. Delete all of them with one `:g`, so only the four things to buy are left.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`^#` matches a `#` at the very start of a line, so `pears` and `bread` are safe.

## Check

`practice.txt` must be the four lines `milk`, `apples`, `pears` and `bread`, in that order (spaces at the end of a line are ignored). The check sees only the saved file, so `/`, `n` and `dd` for each note also pass.
