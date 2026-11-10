+++
key = "chain-of-custody"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Sam images `bkg-02`'s disk and records the image's SHA-256. The image passes to Tom, then to an outside forensic firm, then back to Larkspur, and nobody writes down any of the hand-overs. The hash still matches today.

What has the missing record put at risk?"""
hint = "the matching hash already answers one of these. What does a court want besides unchanged bytes?"

[[check.items.options]]
text = "its integrity"
why = "The hash still matches, so the bytes are the same as when Sam hashed them: integrity is shown."

[[check.items.options]]
text = "its confidentiality"
why = "Confidentiality is about who could read it. A missing log doesn't mean it leaked; the problem is what can be proved in court."

[[check.items.options]]
text = "its completeness"
why = "The image is still whole; nothing suggests part of it is missing."

[[check.items.options]]
text = "its admissibility"
correct = true
why = "With no record of who held it, when and why, the other side can argue it was swapped or handled improperly, and a court may refuse to rely on it."

[[check.items]]
label = "Item 2"
question = """Tom hands the sealed drive holding the image to the forensic firm's courier on Tuesday afternoon.

Which line belongs in the custody log?"""
hint = "a hand-over entry says who gave it to whom, when, what (and how it was sealed), and why. Which line has all four?"

[[check.items.options]]
text = "14:20 3 Nov: T Ellery to J Park (courier), seal 004127, for analysis"
correct = true
why = "It names who handed over and who took it, when, what (the drive by its seal number) and why."

[[check.items.options]]
text = "3 Nov: drive sent by courier to the forensic firm, for analysis, seal intact"
why = "It says what and why, but not who handed it over or who received it, or at what time."

[[check.items.options]]
text = "14:20 3 Nov: T Ellery to J Park, hash matched, all in order"
why = "It has who and when, but not why it moved or which sealed item it was."

[[check.items.options]]
text = "14:20: drive in seal 004127 signed for by courier, sent for forensic analysis"
why = "It has no date and doesn't name who handed it over or which courier took it."

[[check.items]]
label = "Item 3"
question = """Sam imaged `bkg-02` on Saturday at 08:10, but recorded the image's SHA-256 only on Monday at 09:00, when he got back to the office. It has matched at every check since.

What can't Larkspur show?"""
hint = "a hash proves the bytes haven't changed since the moment it was taken. When was that?"

[[check.items.options]]
text = "that the image hasn't changed since Monday morning"
why = "The hash recorded on Monday has matched ever since, so that much is shown."

[[check.items.options]]
text = "who collected it, since the hash was written down days later"
why = "Who collected the image is a matter for the custody log, not the hash, and Sam did."

[[check.items.options]]
text = "that nothing altered it between Saturday and Monday"
correct = true
why = "The hash vouches for the image only from Monday on. For the two days before it, nothing proves it wasn't changed, which is why you hash at collection."

[[check.items.options]]
text = "that SHA-256 is a strong enough hash for a court to rely on"
why = "SHA-256 is a standard, accepted choice. The gap is when it was taken, not the algorithm."
+++
# Chain of custody

## Concept

**Chain of custody** is the record of who had a piece of evidence, when, what they did with it, and why, from collection to court. Three habits keep it:

- **Hash at collection.** Record the SHA-256 of an image as you take it. A later match proves the bytes are unchanged since that moment, not before it.
- **Seal it.** A tamper-evident bag with a numbered seal shows nobody opened it.
- **Log every hand-over:** who gave it, who received it, the date and time, which item (by seal number), and why.

The hash shows **integrity** (unchanged). The custody record supports **admissibility**: whether a court will accept the evidence at all. A matching hash with no record of who held it can still be argued away.

## Example

A school's IT officer finds an unknown USB stick in a staff PC. She bags it under seal 2291, hashes an image of it, and logs each hand-over: to the principal at 10:05, to the police at 15:30, with the reason each time.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | What three unlogged hand-overs put at risk |
| 2 | A hand-over line with everything it needs |
| 3 | What a hash taken two days late can't show |

Item 1: admissibility is the only right pick. Integrity is the tempting trap: the matching hash shows that already. Confidentiality and completeness aren't affected by a missing log.

Item 2: the line with time, both names, the seal number and the reason is the only right pick. Each other line drops at least one of who, when, what or why.

Item 3: the two days before the hash is the only right pick. Monday onwards is proved; who collected it is the log's job; SHA-256 itself is fine.
