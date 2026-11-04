+++
key = "env-file"
revision = 1
work_area = "terminal"
editable = ["show-depot.sh"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Saving settings in a file

## Concept

Exported variables last only as long as the shell: open a new terminal and they're gone. So settings are saved in a file of `export` lines, loaded whenever they're needed.

Running that file with `sh settings.sh` doesn't work: `sh` starts a **new** shell, which sets the variables and then ends, taking them with it. Instead, `.` (a single dot, then a space) runs a file's lines **in this shell**, as if you'd typed them:

```
$ . ./settings.sh
```

The `./` matters: given a bare name, `sh` on Ubuntu looks for the file in the folders commands live in, not in your working folder.

bash and zsh also spell it `source settings.sh`. `.` works in every shell, so this course uses it.

## Example

```
$ echo 'export CLUB=rovers' > club.sh
$ . ./club.sh
$ echo "$CLUB"
rovers
```

The single quotes save the line exactly as typed. Your prompt and paths will look different.

## Try it

Your work folder holds `show-depot.sh`, which prints the `DEPOT` variable it was given. In your work folder:

1. Save a settings file: `echo 'export DEPOT=sydney' > env.sh`
2. Load it into your shell with `.`.
3. Run `sh show-depot.sh` and save what it prints in a new file, `child.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

If `child.txt` is empty, `env.sh` ran in a shell of its own. Load it with a dot and a space, then `./env.sh`.

## Check

The check starts a clean `sh` with no `DEPOT`, loads `env.sh` with `. ./env.sh`, and starts a program from it: that program must receive `DEPOT` as `sydney`. `child.txt` must hold `sydney`.

Mistakes and their messages: no `env.sh`; `env.sh` sets `DEPOT` without `export` ("the child saw nothing"); another value; `child.txt` empty (`env.sh` run with `sh`, not loaded with `.`).
