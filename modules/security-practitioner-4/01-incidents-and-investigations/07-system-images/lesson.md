+++
key = "system-images"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Kenji tells Tom that a spreadsheet of supplier bank details sat on his laptop on Monday, and that he deleted it on Tuesday after a strange email. Tom needs to show what it held, and when it went.

What should Tom take from the laptop's drive?"""
hint = "the spreadsheet is no longer a file. Which copy keeps the parts of the drive that no file uses?"

[[check.items.options]]
text = "a logical copy of every file and folder still on it"
why = "A logical copy takes only the files that exist. The deleted spreadsheet isn't one any more, so it's left behind."

[[check.items.options]]
text = "a bit-level copy of it, every last sector included"
correct = true
why = "A bit-level copy takes every sector, unallocated space and deleted data too, so what's left of the spreadsheet comes with it. Hash it as you take it."

[[check.items.options]]
text = "a snapshot of the laptop as it stands right now"
why = "A snapshot is a virtual machine's state, taken by its hypervisor or cloud provider. Kenji's laptop is a physical machine."

[[check.items.options]]
text = "a memory dump, while the laptop is still switched on"
why = "Memory holds what's running now. A file deleted on Tuesday is on the drive, if anywhere."

[[check.items]]
label = "Item 2"
question = """`bkg-03` runs in Larkspur's cloud account and shows the same beacon as `bkg-02`. At the top of the hour, in four minutes, an automatic job will replace it with a fresh copy. Sam must preserve its exact state before then.

What should he take?"""
hint = "four minutes, and it lives on someone else's hypervisor. Which one is a single action there?"

[[check.items.options]]
text = "a bit-level copy of its disk, sent to the forensic workstation"
why = "A bit-level copy of a whole disk takes far longer than four minutes to send. It can be made later, from a snapshot."

[[check.items.options]]
text = "a logical copy of its /var and /home folders"
why = "A logical copy of two folders misses the rest of the system and any deleted data, and still takes time."

[[check.items.options]]
text = "a memory dump made with a tool copied onto it"
why = "Copying a tool onto a compromised server changes it, and a memory dump leaves the disk behind."

[[check.items.options]]
text = "a snapshot, taken through the provider's console"
correct = true
why = "A snapshot preserves the virtual machine's state at that moment, in one action from outside it, without touching it. A bit-level copy can be made from it later."

[[check.items]]
label = "Item 3"
question = """A depot PC keeps beaconing, but antivirus finds nothing on its disk. The advisory says this malware lives only in RAM, loaded by a script that deletes itself after it runs.

What does Tom need before anyone switches the PC off?"""
hint = "where is the only copy of this malware, and what happens to it when the power goes?"

[[check.items.options]]
text = "a memory dump, taken while it runs"
correct = true
why = "Fileless malware exists only in memory, and a memory dump is the only image that captures it. Switching off destroys it."

[[check.items.options]]
text = "a bit-level copy of its disk"
why = "The disk is worth copying, but the malware isn't on it, and the script deleted itself."

[[check.items.options]]
text = "a logical copy of its user profile folder"
why = "A logical copy takes existing files only, and the malware was never a file there."

[[check.items.options]]
text = "its antivirus quarantine log"
why = "Antivirus found nothing, so its log holds nothing about this malware."
+++
# System images

## Concept

Three kinds of image, each for a different purpose:

- A **memory dump** captures RAM: running processes, network connections, keys, and malware that never touches the disk. It's lost at power-off, so it comes first.
- A **bit-level copy** (a forensic image) takes every sector of a drive, including unallocated space and deleted data. A **logical copy** takes only the files that exist, so it leaves deleted data behind.
- A **snapshot** is a virtual machine's state at a point in time, taken by its hypervisor or cloud provider in one action, from outside the machine.

Hash every image as you take it, and log it in the chain of custody.

## Example

An accounting firm investigates a departed employee. It dumps the memory of her still-running PC, makes a bit-level copy of her laptop's drive to recover deleted invoices, and snapshots the cloud file server she used.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A spreadsheet deleted from a laptop |
| 2 | A cloud server about to be replaced in four minutes |
| 3 | Malware that lives only in RAM |

Item 1: a bit-level copy is the only right pick. A logical copy is the tempting trap: it takes only files that still exist. A snapshot is for virtual machines; memory doesn't hold a deleted file.

Item 2: a snapshot is the only right pick. A bit-level copy is the tempting trap, but sending a whole disk takes too long; a logical copy misses most of it, and copying a tool on changes the server.

Item 3: a memory dump is the only right pick. A bit-level copy is the tempting trap, but the malware isn't on the disk; the profile folder and the antivirus log hold nothing of it.
