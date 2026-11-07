+++
key = "service-account-management"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The nightly backup jobs on Larkspur's three Windows file servers all run as one service account, `svc-backup`. Its password was typed into each job's settings six years ago and has never changed: the one time Sam tried, two of the jobs failed that night. Two of the admins who set it up have since left Larkspur.

What's the best fix?"""
hint = "the trouble isn't where the password is kept. It's that people know it and it can't change. Which option removes both?"

[[check.items.options]]
text = "a gMSA, whose password the directory rotates and no one knows"
correct = true
why = "The directory sets and rotates a long random password that only the three servers can fetch: nobody knows it, so nobody leaving matters, and no job breaks."

[[check.items.options]]
text = "the password in a vault, checked out only when an admin needs it"
why = "Better kept, but it's still one fixed password typed into three jobs, still known to the admins who left, and changing it still breaks the jobs."

[[check.items.options]]
text = "a new password today, with a reminder to change it every 90 days"
why = "The leavers lose it today, but each change means retyping it into every job, which is how it got stuck for six years."

[[check.items.options]]
text = "a separate admin account for each admin who runs the backups"
why = "That's for people's admin work. The jobs still run as svc-backup, with the same old password."

[[check.items]]
label = "Item 2"
question = """Sam's one account is a domain admin. It's also the account he reads email with and browses the web as. Last week he opened a link in an email that turned out to be malicious, and the endpoint tool stopped the download just in time.

Tom wants the next click like that to have far less reach. What should change?"""
hint = "the click came from his everyday work. What was that everyday work running as?"

[[check.items.options]]
text = "multi-factor sign-in on Sam's account"
why = "It makes his sign-in harder to steal, but the malicious link was opened inside a session he'd already signed in to, with full admin rights."

[[check.items.options]]
text = "a separate admin account, used only for admin work"
correct = true
why = "His email and browsing then run with an ordinary account's rights, so a bad click can't use domain admin."

[[check.items.options]]
text = "a gMSA for Sam, so his password rotates on its own"
why = "Managed service accounts are for services, not people, and rotating the password doesn't limit what a click can do."

[[check.items.options]]
text = "domain admin removed, with no admin account for Sam at all"
why = "Sam's job needs admin rights. The point is to use them only when he means to."
+++
# Service account management

## Concept

Security basics: a service account needs an owner, only the access its job needs, and review. Two harder problems remain:

- **Passwords that never change.** A service account's password is typed into each job's settings, so changing it breaks the jobs, so it never changes, and everyone who ever saw it still knows it. A **group managed service account** (gMSA, the name in Windows domains for a managed service account) has a password nobody knows: the directory sets a long random one and rotates it, and only the servers in its group can fetch it.
- **Least privilege access accounts.** An admin keeps two accounts: an everyday one for email and browsing, and an admin one used only for admin work. A bad click on the everyday account then runs with ordinary rights.

**Privilege creep** (Security basics) hits service accounts too: rights added for a one-off job tend to stay.

## Example

A school's IT officer reviews its timetable sync's service account. It was given write access to every staff folder for a one-off migration two years ago, and still has it. She takes the access back, leaving the one folder the sync needs: that was **privilege creep** on a service account.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Fixing a service account password that can't be changed |
| 2 | Limiting what an admin's everyday click can reach |

Item 1: a gMSA is the only right pick: the directory rotates a password nobody knows, so leavers don't matter and no job breaks. The vault is the tempting trap (still one fixed, known password typed into the jobs); a 90-day reminder repeats the problem; separate admin accounts are for people. Item 2: a separate admin account used only for admin work is the only right pick. Multi-factor sign-in is the tempting trap (the click happened inside a signed-in admin session); a gMSA is for services; and Sam's job needs admin rights.
