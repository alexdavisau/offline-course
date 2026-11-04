+++
key = "sed-whole-line"
revision = 1
work_area = "terminal"
editable = ["config/sshd_config"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# sed: replacing a whole setting

## Concept

In a pattern, `.` matches any one character and `*` means "any number of the one before, even none". Together, `.*` matches **any run of characters**: the rest of a line, whatever it holds.

So this replaces a whole setting, whatever its value was:

```
sed 's/^Colour .*/Colour blue/' app.conf
```

The `^` matters: without it, `Colour .*` also matches inside a comment such as `# Colour red was too bright`, and that line changes too.

For two changes in one pass, give each its own `-e`:

```
sed -e 's/^Colour .*/Colour blue/' -e 's/^Size .*/Size 12/' app.conf
```

## Example

```
$ cat club.conf
# Courts open at 7
Courts 4
Opens 7
$ sed 's/^Opens .*/Opens 6/' club.conf
# Courts open at 7
Courts 4
Opens 6
```

Your prompt and paths will look different.

## Try it

Harden the tracking server's SSH settings. From `config/sshd_config`, save a new file, `sshd_config.hardened`, in the work folder, where:

- the `PermitRootLogin` setting reads `PermitRootLogin no`;
- the `PasswordAuthentication` setting reads `PasswordAuthentication no`;
- every other line, comments and blank lines included, is unchanged.

Leave `config/sshd_config` as it is.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Look at the comment lines: one of them mentions a setting you're changing.

## Check

`sshd_config.hardened` must be `config/sshd_config` with exactly those two lines changed (written into the check), and `config/sshd_config` must be unchanged.

Mistakes and their messages: no `^` (the comment `#PermitRootLogin prohibit-password` changes too); only one of the two settings changed; `s/yes/no/` (other settings change as well); `config/sshd_config` itself changed.
