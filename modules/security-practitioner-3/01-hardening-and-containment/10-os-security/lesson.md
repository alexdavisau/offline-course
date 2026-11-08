+++
key = "os-security"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Booking's servers run SELinux. This morning Sam found an audit log line saying SELinux denied the web server reading a file outside its folders, at 02:14.

The web server's own log shows that same read, at 02:14, succeeding. What explains both?"""
hint = "SELinux has three modes. In which one is a line saying denied written while the action goes ahead?"

[[check.items.options]]
text = "SELinux is permissive: it logs what breaks its policy, but allows it"
correct = true
why = "Permissive mode records every action the policy forbids but doesn't stop it, which is how a new policy is tested. Enforcing mode would have blocked the read."

[[check.items.options]]
text = "SELinux is enforcing, and wrote the line after the read had finished"
why = "Enforcing mode checks before the action and blocks it, so a denied read can't succeed."

[[check.items.options]]
text = "the file's own permissions allowed the read, and they outrank SELinux"
why = "SELinux applies on top of ordinary permissions: both must allow an action, so a denial would still block it."

[[check.items.options]]
text = "SELinux is disabled, so the line is left over from before it was off"
why = "A disabled SELinux writes nothing at all, and the line is from 02:14 this morning."

[[check.items]]
label = "Item 2"
question = """The 60 office PCs are Windows, joined to Larkspur's domain. Rosa wants USB storage drives blocked on all of them, including PCs added later, with no way for staff to turn it back on.

Keyboards and mice plug into USB too, and must keep working."""
hint = "which option is set once, centrally, and reapplied to every domain PC, new ones included?"

[[check.items.options]]
text = "the same setting in each PC's own local security policy, set by hand"
why = "Sixty PCs by hand, new PCs missed unless someone remembers, and anyone who is an administrator on a PC can undo it."

[[check.items.options]]
text = "an EDR rule that raises an alert when any USB drive is plugged in"
why = "It tells someone after the drive is in use; it doesn't block it."

[[check.items.options]]
text = "a Group Policy object for the office PCs, denying removable storage"
correct = true
why = "Group Policy is set once on the domain and reapplied to every PC in its scope, new ones included; staff can't override it, and keyboards and mice aren't storage."

[[check.items.options]]
text = "USB turned off in each PC's firmware settings, behind a password"
why = "That stops keyboards and mice too, and still has to be done PC by PC."
+++
# Operating system security

## Concept

An operating system is hardened like any other system (**Hardening to a benchmark**), and two tools enforce settings on it:

- **Group Policy** sets Windows settings centrally. A **Group Policy object** (GPO) is linked to a set of domain computers or users and reapplied regularly, so new PCs get it and local changes are put back.
- **SELinux** adds **mandatory access control** to Linux: a policy, not the file's owner, decides what each process may touch, on top of ordinary permissions. Both must allow an action. It runs in one of three modes:

| Mode | Policy breaches |
|---|---|
| enforcing | blocked and logged |
| permissive | logged, then allowed |
| disabled | not checked at all |

`getenforce` prints the mode. Permissive is for testing a new policy; leaving a server in it means the policy protects nothing.

## Example

A clinic's Linux server runs SELinux enforcing. A new backup tool fails: SELinux blocks it from reading the patient folders. Rather than switching SELinux off, the admin adds a policy rule letting that one tool read them, and the rest of the policy stays in force.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A logged denial for an action that succeeded |
| 2 | Blocking USB storage on every domain PC |

Item 1: permissive mode is the only right pick: it logs breaches and allows them. Enforcing is the tempting trap (it would have blocked the read); ordinary permissions don't outrank SELinux; a disabled SELinux logs nothing.

Item 2: a Group Policy object denying removable storage is the only right pick: set once, reapplied to every domain PC. Local security policy is the tempting trap (by hand, missed on new PCs, undone by local admins); an EDR alert doesn't block; firmware settings stop keyboards and mice too.
