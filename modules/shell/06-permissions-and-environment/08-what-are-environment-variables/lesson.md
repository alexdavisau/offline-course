+++
key = "what-are-environment-variables"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """
You type these two lines. `show-depot.sh` holds one command, which prints `$DEPOT`.

```
$ DEPOT=sydney
$ sh show-depot.sh
```

What does `show-depot.sh` print?"""
hint = "sh show-depot.sh starts a new program. What does a new program receive?"

[[check.items.options]]
text = "`sydney`"
why = "Only exported variables are passed to the programs you start."

[[check.items.options]]
text = "an empty line"
correct = true
why = "DEPOT was set but never exported, so the new sh never received it, and $DEPOT is empty there."
+++
# Environment variables

## Concept

The shell keeps named values called **variables**. Set one with a name, `=` and a value, with **no spaces** round the `=`:

```
$ CITY=perth
$ echo "$CITY"
perth
```

`$` in front of the name reads the value. Wrap it in double quotes, `"$CITY"`, so a value with spaces stays one piece.

A variable set like this belongs to **this shell only**. Every program you start, such as `sh script.sh`, is a new program that gets its own copy of the **environment**: the variables that were **exported**. So `export` marks one to pass on:

```
$ export CITY
```

From then on every program started from this shell receives `CITY`. `export CITY=perth` sets and exports in one go. Programs read settings this way: `HOME` is your home folder, and `PATH`, coming soon, says where commands live.

## Example

`show-club.sh` prints `$CLUB`:

```
$ export CLUB=rovers
$ sh show-club.sh
rovers
```

`CLUB` was exported, so the new `sh` received it. Your prompt will look different.

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (b): an empty line. `DEPOT=sydney` sets the variable in your shell only; without `export`, `sh show-depot.sh` starts a program that never received it.
