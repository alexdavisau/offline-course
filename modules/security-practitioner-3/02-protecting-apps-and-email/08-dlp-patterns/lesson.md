+++
key = "dlp-patterns"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Rosa's new DLP rule on outgoing email flags any run of 16 digits as a card number. In its first week it flagged 2,300 emails, nearly all of them because of parcel barcodes, which are 16 digits too.

What cuts the false alarms and still catches real card numbers?"""
hint = "the barcodes already are exactly 16 digits. What do real card numbers have that most other 16-digit numbers don't?"

[[check.items.options]]
text = "flag only runs of exactly 16 digits, with no other digits or letters next to them"
why = "The barcodes are runs of exactly 16 digits too, so they'd still be flagged."

[[check.items.options]]
text = "flag only the card numbers on a list of those stolen in a breach elsewhere last year"
why = "A block list of known numbers misses every other card, including all of Larkspur's own customers'."

[[check.items.options]]
text = "flag a run of 16 digits only when it also passes the Luhn check"
correct = true
why = "Only about one random number in ten passes Luhn, so most barcodes drop out, while every real card number still matches."

[[check.items.options]]
text = "encrypt every outgoing email that holds a run of 16 digits"
why = "That changes what happens to flagged email, not which email is flagged: the barcodes still trigger it."

[[check.items]]
label = "Item 2"
question = """Work it out on paper. Which of these teaching numbers (none is a card number) passes the Luhn check?"""
hint = "start from the right: the last digit is never doubled."

[[check.items.options]]
text = "58347"
correct = true
why = "From the right: 7, then 4 doubled is 8, then 3, then 8 doubled is 16, less 9 is 7, then 5. 7 + 8 + 3 + 7 + 5 = 30, which ends in 0."

[[check.items.options]]
text = "58312"
why = "It passes only if you double from the wrong end, starting with the last digit."

[[check.items.options]]
text = "58348"
why = "It passes only if you forget to subtract 9 from the doubled 8."

[[check.items.options]]
text = "58340"
why = "Its digits add up to 20 if you double nothing, but Luhn doubles every second digit."

[[check.items]]
label = "Item 3"
question = """The drivers' laptops hold Hollin Pharma delivery records. Rosa must stop a driver uploading those records to a personal cloud drive, including from a hotel's Wi-Fi, where the laptop isn't on Larkspur's network.

Which kind of DLP does that?"""
hint = "where is the laptop when the upload happens, and what can see it there?"

[[check.items.options]]
text = "network DLP at head office's content filter, watching outgoing traffic"
why = "On a hotel's Wi-Fi the laptop isn't behind head office's filter, so the upload never passes it."

[[check.items.options]]
text = "endpoint DLP, an agent on each laptop that checks every upload"
correct = true
why = "The agent runs on the laptop itself, so it sees each upload, whatever network the laptop is on."

[[check.items.options]]
text = "cloud DLP on the shared file storage where the records are kept"
why = "It controls sharing from Larkspur's own storage service, not a file sent from the laptop to someone's personal drive."

[[check.items.options]]
text = "a DLP rule on outgoing email that blocks Hollin delivery records"
why = "An upload to a cloud drive isn't an email, so this rule never sees it."
+++
# Data loss prevention

## Concept

**Data loss prevention (DLP)** finds sensitive data and stops it leaving: by **pattern** (a card number), by keyword, or by a fingerprint of known documents. It runs on **endpoints** (what a device does with files), on the **network** (outgoing email and web traffic, often at a content filter) and in **cloud** services (files shared from storage).

A pattern alone raises false alarms: lots of things are 16 digits long. Card numbers end in a check digit, set so the number passes the **Luhn check**, which catches every single-digit typo and most swaps of two neighbouring digits:

1. Starting from the right, double every second digit: the second-last, the fourth-last, and so on.
2. If a doubled digit is over 9, subtract 9.
3. Add up all the digits. A valid number's total ends in 0.

## Example

The usual worked example is `79927398713` (not a card number). From the right: 3, **1→2**, 7, **8→16→7**, 9, **3→6**, 7, **2→4**, 9, **9→18→9**, 7. The total is **70**, which ends in 0, so it passes.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Cutting a card-number rule's false alarms |
| 2 | Working out the Luhn check by hand |
| 3 | Where DLP must run to see an upload from a hotel |

Item 1: adding the Luhn check is the only right pick. Requiring exactly 16 digits is the tempting trap (the barcodes are exactly 16 digits); a list of stolen numbers misses every other card; encrypting changes the action, not the alarm.

Item 2: 58347 is the only right pick (total 30). Each other option passes under one typical mistake: 58312 if you double from the wrong end (the tempting trap), 58348 if you don't subtract 9, 58340 if you double nothing.

Item 3: endpoint DLP is the only right pick: it runs on the laptop. Network DLP at the content filter is the tempting trap (from a hotel, the upload never passes it); cloud DLP watches Larkspur's own storage; an email rule never sees an upload.
