+++
key = "cut"
revision = 1
work_area = "terminal"
editable = ["logs/access.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# cut: picking columns

## Concept

Many files are **columns**: each line split into **fields** by one character, such as a space or a comma. `cut` keeps only the fields you ask for:

```
$ cut -d ',' -f 2 people.csv
```

- `-d` names the **delimiter**, the character between fields: here a comma. In quotes, `' '` is a space;
- `-f` picks fields by number, counting from 1. `-f 1,3` keeps the first and third.

Without `-d`, `cut` splits at tab characters. Two spaces in a row make an empty field between them, so cut counts every single space.

## Example

`team.txt` holds lines such as `Priya 14 Sydney`:

```
$ cut -d ' ' -f 3 team.txt
Sydney
Melbourne
```

Your prompt and paths will look different.

## Try it

Each line of `logs/access.log` starts with the **address** of the computer that made the request, then a space.

Save the address column, one per line, for every line of the log, in a new file, `ips.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The fields here are split by spaces, and the address is the first one.

## Check

`ips.txt` must hold the first field of each of the log's 30 lines, in order (written into the check).

Mistakes and their messages: no `-d ' '` (whole lines); another field or several fields; a different number of lines.
