+++
key = "deception"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Rosa worries that someone could copy Hollin's delivery records out of the booking system and sell them. She wants an alert if a copy is ever used, wherever it ends up, even far from Larkspur's network.

Which bait fits?"""
hint = "the copy may end up on someone else's computer, where nothing of Larkspur's is watching."

[[check.items.options]]
text = "a file named `hollin-deliveries.xlsx` on the file share"
why = "It alerts when someone opens it on the share. A copy of the database never touches that file."

[[check.items.options]]
text = "a made-up Hollin delivery, with a phone and email Larkspur watches"
correct = true
why = "Anyone who uses the copy to contact that delivery reaches Larkspur's monitored number or inbox, wherever the copy went."

[[check.items.options]]
text = "a fake booking server, left open where an attacker would find it first"
why = "It shows how attackers break in and wastes their time, but says nothing about records already copied."

[[check.items.options]]
text = "an unused database account with a tempting name, alerting on any sign-in"
why = "It catches someone trying to sign in, not someone using records they've already taken."

[[check.items]]
label = "Item 2"
question = """Tom wants early warning of an attacker who is already inside the network and has started trying accounts, as attackers do once they've listed a directory's names.

No one at Larkspur should ever sign in except as themselves. Which bait fits?"""
hint = "what would an attacker who is trying accounts reach for, and what would no one else ever touch?"

[[check.items.options]]
text = "a fake API key, planted in the tracking app's code repository"
why = "It alerts if the code leaks and someone uses the key; it says nothing about accounts being tried inside."

[[check.items.options]]
text = "a decoy file of passwords on the file share, alerting when it's opened"
why = "It catches someone browsing the share, which an attacker trying accounts may never do."

[[check.items.options]]
text = "a fake server facing the internet, logging everyone who probes it"
why = "It watches outsiders probing from the internet, not an attacker already inside."

[[check.items.options]]
text = "an account with an admin-sounding name that no person or job ever uses"
correct = true
why = "That's a canary account: any sign-in attempt on it, right password or not, is an attacker, with almost no false alarms."

[[check.items]]
label = "Item 3"
question = """Sam puts a decoy file, `payroll-2026.xlsx`, on the main file share. At 02:00 the next morning, its alert fires.

The read came from the backup server's service account, at the moment the nightly backup job started. That job reads every file on the share each night, and it ran as usual. What should Sam do?"""
hint = "who else reads every file on the share each night?"

[[check.items.options]]
text = "exclude the decoy from the backup job, and keep alerting on it"
correct = true
why = "Bait only works if nothing legitimate touches it. Exclude it from the job (or leave the job's reads out of the alert), and any read that's left is worth an alert."

[[check.items.options]]
text = "isolate the backup server: it read the decoy, so it must be compromised"
why = "The read matches the scheduled job exactly: same account, same moment. That's the job doing its work, not an attacker."

[[check.items.options]]
text = "move the decoy onto a fake server, where the backup job can't see it"
why = "A file on a fake server only catches someone who reaches that server, not someone browsing the real share."

[[check.items.options]]
text = "remove the decoy: bait doesn't work on a backed-up share"
why = "They work well there, as long as the bait is kept out of the jobs that read everything."
+++
# Deception: honey and canaries

## Concept

**Deception** technology is bait that no legitimate person or process should ever touch, so any touch is an alert with almost no false alarms. Each kind catches something different:

- a **honeypot** is a fake system that looks worth attacking; a **honeynet** is a network of them. They show attackers' methods and waste their time.
- a **honeyfile** is a tempting fake file on a real share; opening it raises an alert.
- a **honeytoken** is fake data or a fake credential (a record, an API key) planted where a thief would find it. Any use, anywhere, raises an alert, and shows where it leaked from.
- a **canary account** is a real account that nobody uses; any sign-in attempt is an alert.

Two rules: keep bait out of every legitimate job, or the alerts drown in noise, and wall honeypots off so they can't become a way in.

## Example

A community radio station puts a file named `donor-passwords.xlsx` on its shared drive. It holds nothing real, and nobody at the station has any reason to open it.

One Saturday night an alert fires: a volunteer's account has opened it. The volunteer is asleep at home, and the account turns out to be hijacked. The **honeyfile** caught someone browsing the drive. It can only fire where it sits, though: a copy taken off the drive would never raise an alert.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Detecting stolen records used far from Larkspur |
| 2 | An attacker inside trying accounts |
| 3 | A decoy file that a legitimate job reads |

Item 1: a made-up delivery with a monitored phone and email (a honeytoken) is the only right pick: any use of the copy reaches Larkspur, wherever it went. The decoy file on the share (a honeyfile) is the tempting trap (it only alerts when opened on the share); a fake server (honeypot) and an unused account (canary) don't see records already taken.

Item 2: an admin-sounding account nobody uses (a canary account) is the only right pick. A fake API key (honeytoken) only fires if the code leaks; a decoy file (honeyfile) needs someone browsing the share; an internet-facing fake server (honeypot) watches outsiders.

Item 3: keeping the bait out of the backup job is the only right pick: the read matches the scheduled job exactly, and bait must be something no legitimate process touches. Isolating the backup server is the tempting trap; moving the decoy to a fake server stops it watching the share; decoy files do work on backed-up shares.
