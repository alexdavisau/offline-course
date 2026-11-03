+++
key = "script-variables"
revision = 1
work_area = "editor"
editable = ["report.sh"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/report.sh\""]
+++
# Variables in a script

## Concept

A script sets a variable with `name=value`, and reads it back with `$name`, as at the prompt:

```
team=Rovers
echo "Go $team"
```

- **No spaces round `=`.** `team = Rovers` makes bash run a command called `team`, with `=` and `Rovers` as its words, and fail.
- **Use double quotes** round a line holding `$name`, so the value goes in. Single quotes keep `$team` exactly as typed.
- **`${name}`** marks where the name ends, for when letters follow straight after it: `"${team}FC"` gives `RoversFC`, where `"$teamFC"` looks for a variable called `teamFC`, which is empty.

Set a value once, at the top, and use the variable everywhere after: changing it then means changing one line.

## Example

```
#!/usr/bin/env bash
club=Harriers
echo "Club: $club"
```

Press **Run**, and it prints `Club: Harriers`.

## Try it

In `report.sh`, set a variable called `depot` to `Sydney`, then print it in a line that reads exactly:

```
Depot: Sydney
```

Print it from the variable, not typed out. Press **Run** to try it, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If Run says `depot: command not found`, take the spaces out from round the `=`.

## Check

The check runs a copy of `report.sh` with `bash`: it must print `Depot: Sydney`. Then it changes the `depot=` line in the copy to `depot=Melbourne` and runs it again: it must print `Depot: Melbourne`, so the line must come from the variable.

Mistakes and their messages: a space round `=` ("a space round = makes bash run depot as a command"); single quotes (`$depot` printed as typed); `Sydney` typed into the `echo` line; a variable with another name.
