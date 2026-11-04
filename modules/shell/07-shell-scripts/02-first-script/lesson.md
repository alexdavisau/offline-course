+++
key = "first-script"
revision = 1
work_area = "editor"
editable = ["hello.sh"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/hello.sh\""]
+++
# Your first script

## Concept

From here on you write scripts in the editor, not in the terminal. A script starts with its shebang on line 1, with nothing before it, not even a blank line:

```
#!/usr/bin/env bash
```

Then come its commands, one per line.

**Run** runs the script with bash, as `bash hello.sh` would in the terminal, and shows what it prints. It saves the file first. Run as often as you like: it records nothing.

The editor shows `.sh` files as plain text, without colours.

## Example

A script for a school's morning bell:

```
#!/usr/bin/env bash
# bell.sh: the morning bell
echo 'Good morning'
echo 'Classes start at 9'
```

Press **Run**, and it prints:

```
Good morning
Classes start at 9
```

## Try it

`hello.sh` is open in the editor. Replace its two comment lines with a script that prints exactly these two lines:

```
Larkspur ops kit
Ready.
```

Line 1 must be the shebang. Press **Run** to try it, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If the check says line 1 isn't a shebang, make sure `#!/usr/bin/env bash` is the very first line, with no blank line or comment above it.

## Check

The check runs a copy of `hello.sh` with `bash`. Line 1 must be a shebang naming `bash` or `sh` (`#!/usr/bin/env bash`, `#!/bin/bash` and `#!/bin/sh` all count), and the script must print exactly `Larkspur ops kit` then `Ready.`, nothing else.

Mistakes and their messages: no shebang, or not on line 1; a shebang naming another program; a missing full stop or another line; a command bash couldn't run.
