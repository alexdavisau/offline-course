+++
key = "harden-the-dock-server"
work_area = "editor"
editable = ["sshd_config"]
project = true
builds_on = ["hardening-baselines", "harden-sshd"]

[check]
type = "criteria"

[[check.items]]
name = "root can't sign in"
[check.items.check]
type = "python"
script = "check.py"
args = ["root"]
timeout_secs = 15

[[check.items]]
name = "passwords are off"
[check.items.check]
type = "python"
script = "check.py"
args = ["passwords"]
timeout_secs = 15

[[check.items]]
name = "few tries allowed"
[check.items.check]
type = "python"
script = "check.py"
args = ["tries"]
timeout_secs = 15

[[check.items]]
name = "dead connections are dropped"
[check.items.check]
type = "python"
script = "check.py"
args = ["dead"]
timeout_secs = 15

[[check.items]]
name = "only the ops group signs in"
[check.items.check]
type = "python"
script = "check.py"
args = ["groups"]
timeout_secs = 15

[[check.items]]
name = "a legal banner is shown"
optional = true
[check.items.check]
type = "python"
script = "check.py"
args = ["banner"]
timeout_secs = 15
+++
# Project: harden the dock server

## Concept

This is the chapter's project. There's no new idea in it: you'll bring a whole server to a written standard, as in **Hardening to a benchmark**, reading its config the way sshd does, as in **Harden SSH**.

The Geelong depot's dock server syncs the scanners and prints manifests. It was set up in a hurry two years ago, by someone who has since left. Tom wants it on Larkspur's SSH standard before Hollin's auditors visit, and every setting must be the value sshd really uses.

## Example

One step, on different data: a museum's server, where a setting sits inside a `Match` block.

```
LoginGraceTime 120
Match Address 192.0.2.0/24
    LoginGraceTime 30
```

Line 1 is the global value. Lines 2 and 3 apply only to connections from `192.0.2.0/24`, so everyone else still gets **120** seconds. To change it for everyone, change line 1.

## Try it

`sshd_config` in the editor is the dock server's. Bring it to Larkspur's SSH standard:

| Setting | Standard |
|---|---|
| `PermitRootLogin` | `no` |
| `PasswordAuthentication` | `no` |
| `KbdInteractiveAuthentication` | `no` |
| `MaxAuthTries` | 1 to 3 |
| `ClientAliveInterval` | 1 to 300 |
| `ClientAliveCountMax` | 1 to 3 |
| `AllowGroups` | `ops`, and no other group |
| `Banner` (stretch) | `/etc/issue.net`, the legal notice |

Notes from the standard:

- `ChallengeResponseAuthentication` is the old name of `KbdInteractiveAuthentication`; sshd reads them as one setting.
- `ClientAliveInterval` checks a quiet connection every so many seconds, and `ClientAliveCountMax` is how many unanswered checks end it. A count of 0 turns dropping off.
- Group names are matched exactly, capitals included. `AllowGroups` lines add up: every line's groups get in.
- `Banner` takes the full path of the file to show.

Nothing that needs passwords may stay on this server. Leave the rest of the file as it is. Goals tick off one at a time. Save with Ctrl+S (Cmd+S on a Mac), then press **Check**. Press **Reset** to go back to the starting file.

## Hint

For each setting, find the first line that sets it, in any capitals and under either name (for `AllowGroups`, every line), then look for a `Match` block at the end of the file.

## Check

Five named goals, plus a stretch goal, each a `python` check reading `sshd_config` as sshd does (`_lib/sshdcheck.py`: for most keywords the first value wins, but `AllowGroups`, `AllowUsers`, `DenyGroups` and `DenyUsers` lines add up; keywords in any capitals, single or double quotes, a second value failing, `Keyword=value` allowed, comments ignored, only settings above the first `Match` line global, and no `Match` block allowed to weaken a goal's setting). Every goal also fails if `Subsystem` or `UsePAM` is gone, and on a line that looks like a misspelt keyword of that goal.

The starter's traps, and what each gives:

- **root can't sign in:** `PermitRootLogin prohibit-password` on line 31 fails as still letting root in with a key; `no` in any capitals passes.
- **passwords are off:** `PasswordAuthentication no` on line 55 is already right, but the `Match Address 10.20.0.0/16` block at line 123 sets it to `yes` for the depot network: it fails until that line or block goes. `ChallengeResponseAuthentication yes` on line 60 fails under its old name; `ChallengeResponseAuthentication no` or `KbdInteractiveAuthentication no` there passes.
- **few tries allowed:** `MaxAuthTries 6` on line 33; 0 fails as locking everyone out.
- **dead connections are dropped:** `ClientAliveInterval 600` on line 96 (too long) and `ClientAliveCountMax 0` on line 97 (turns dropping off, since OpenSSH 8.2) both fail; 0 for the interval fails too.
- **only the ops group signs in:** `AllowGroups ops dock-staff` on line 10 fails naming dock-staff. Every global `AllowGroups` line counts, since they add up, so adding `AllowGroups ops` above or below line 10 still fails until dock-staff goes; two lines that both say only `ops` pass. `OPS` fails as capitals; any other extra group fails.
- **a legal banner is shown** (stretch): `Banner none` on line 106 fails; only `/etc/issue.net`, the standard's legal notice, passes. `/etc/issue` fails as the local console's sign-in text, and any other path names the standard's file.

Settings moved into a `Match` block, or added below a wrong first value, fail with their own messages, as in Harden SSH.

It draws on: Hardening to a benchmark; and Harden SSH.
