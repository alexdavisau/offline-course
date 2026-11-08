+++
key = "harden-sshd"
work_area = "editor"
editable = ["sshd_config"]

[check]
type = "python"
script = "check.py"
+++
# Harden SSH

## Concept

The SSH server, sshd, reads its settings from `sshd_config`: one per line, a keyword then its value.

```
Port 2222
#X11Forwarding no
```

- A line starting `#` is a comment and sets nothing: sshd uses its built-in default for that keyword.
- Keywords work in any capitals; values such as names and paths don't.
- **For most keywords, sshd uses the first value it reads**, and a second line further down changes nothing. List keywords (`AllowGroups`, `AllowUsers`, `DenyGroups`, `DenyUsers`) add each line's values up instead.
- A `Match` line starts a block that runs to the next `Match` or the end. Its settings apply only to the connections it matches, and override the ones above for them. A baseline setting goes above any `Match`.

On a real server, `sudo sshd -T` prints every value sshd will use, which is the way to prove a change took.

## Example

A library's server has these lines, in this order:

```
#LogLevel INFO
LogLevel VERBOSE
Port 22
loglevel ERROR
```

What does sshd use for `LogLevel`? Line 1 is a comment. Line 2 is the first value sshd reads, so it's **VERBOSE**: the lower-case `loglevel` on line 4 is the same keyword, read later, and changes nothing.

## Try it

`sshd_config` in the editor is the tracking site's web server's config. Bring it to Larkspur's baseline:

- `PermitRootLogin no`: root can't sign in at all;
- `PasswordAuthentication no`: keys only, no passwords;
- `MaxAuthTries 3` or fewer: sign-in attempts per connection.

Make sure each is the value sshd will really use. Leave the rest of the file as it is. Save with Ctrl+S (Cmd+S on a Mac), then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Search the whole file for each keyword, in any capitals, and find the first line that isn't a comment. That's the line to change; a new line further down does nothing.

## Check

A `python` check reads `sshd_config` as sshd does (`_lib/sshdcheck.py`): comments and blank lines skipped, keywords in any capitals, `Keyword=value` allowed, double or single quotes allowed, a word starting with `#` ending the line, the first value for each of these keywords used, a line with a second value failing (sshd won't start), and only settings above the first `Match` line counting as global (a `Match` block that sets one of the three to anything weaker fails too).

The starter's traps, and what each gives:

- `PermitRootLogin yes` on line 11, above the stock `#PermitRootLogin prohibit-password`, and Sam's `PermitRootLogin no` at the end: leaving line 11 fails with "line 127 changes nothing". `prohibit-password` and `without-password` fail as still letting root in with a key; `forced-commands-only` fails as not `no`.
- `maxauthtries 6` on line 12, in small letters: uncommenting the stock `#MaxAuthTries 6` lower down, or adding a line at the end, fails with "line 12 is the value sshd uses". 1, 2 and 3 pass; 0 (which locks everyone out), 4 and more, and anything not a whole number fail.
- The commented `#PasswordAuthentication yes` sets nothing; the live `PasswordAuthentication yes` is on line 124. Changing the stock line to `PasswordAuthentication no` in its place passes, since it then comes first.
- Yes and no pass in any capitals (sshd reads them so).
- A line that looks like a misspelt PermitRootLogin, PasswordAuthentication or MaxAuthTries fails (sshd won't start with an unknown keyword).
- The rest of the file must stay: a file without `Subsystem` (SFTP stops) or `UsePAM` fails, so replacing the file with three lines doesn't pass. Other changes, such as `X11Forwarding no`, are allowed.

It draws on: Hardening to a benchmark.
