+++
key = "data-types-and-states"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Last night the tracking app's server ran short of memory. To make room, its operating system wrote part of the app's memory to the swap file on its disk, including customer addresses the app had decrypted to plan routes. This morning Sam finds them still there, readable.

What state are the addresses in now, in the swap file?"""
hint = "ask where the addresses are now, not where they came from."

[[check.items.options]]
text = "in use: they came from the app's memory, so memory rules apply"
why = "That's where they came from. The swap file is on the disk, so the copy is at rest."

[[check.items.options]]
text = "at rest: they're on a disk now, so encryption at rest applies"
correct = true
why = "Anything written to a disk is at rest, even a copy the system made by itself. Encrypting the disk, swap included, protects it."

[[check.items.options]]
text = "in transit: they moved from the app's memory to the disk"
why = "In transit means crossing a network. Moving from memory to the server's own disk is a write to storage."

[[check.items.options]]
text = "none of the three: a swap file only holds data for a while"

[[check.items]]
label = "Item 2"
question = """Hollin's auditor asks how patients' addresses are protected while the routing service works on them. They're encrypted in the database, sent to the service over TLS, and decrypted only inside the service. Larkspur's cloud provider runs the servers, and Hollin wants the provider's own staff unable to read the addresses at any point.

Which addition closes the gap Hollin is worried about?"""
hint = "TLS and the database's encryption are in place. Where are the addresses still readable?"

[[check.items.options]]
text = "a second layer of TLS between the database and the service"
why = "The addresses are already encrypted on the way. The gap is where they're decrypted."

[[check.items.options]]
text = "full-disk encryption on the servers the routing service runs on"
why = "Disk encryption protects data at rest. The addresses the service works on are in memory, decrypted."

[[check.items.options]]
text = "a longer key for the database's encryption at rest"

[[check.items.options]]
text = "running the service inside a secure enclave on its servers"
correct = true
why = "While the service works on them, the addresses are decrypted in memory: in use. An enclave keeps that memory unreadable even to the server's administrators."

[[check.items]]
label = "Item 3"
question = """Before the audit, Rosa must find every place Hollin's patients are named. Two sources hold names: the booking database, where each booking has a recipient column, and the shared delivery mailbox, where drivers and Hollin's pharmacists swap emails, photos of signed delivery slips and scanned notes.

Which source will be harder to search and label, and why?"""
hint = "where would a patient's name sit in each source: in one column, or anywhere at all?"

[[check.items.options]]
text = "the mailbox: its data has no fixed fields a query can point at"
correct = true
why = "The mailbox is unstructured: a name can be anywhere, in a sentence, a photo or a scan. The database's names sit in one column that a query can find."

[[check.items.options]]
text = "the database: its rows are encrypted at rest, so they can't be read"
why = "Encryption at rest stops a thief with the disk, not Rosa searching through the booking system."

[[check.items.options]]
text = "the database: structured data holds more names in each record"

[[check.items.options]]
text = "neither: a name is just as easy to find wherever it's stored"
why = "A query finds the database's names in one column. In the mailbox they're in sentences, photos and scans."
+++
# Data types and states

## Concept

Data comes in two **types**. **Structured** data has fixed fields, such as a database table or a CSV file, so a query can point at a column. **Unstructured** data has none: emails, documents, photos, chat. It's harder to find, label and protect.

Data is also in one of three **states**, each protected its own way:

- **At rest**: stored on a disk, a phone or a backup, including copies a system makes by itself, such as a swap file or a cache. Encryption at rest and access control protect it.
- **In transit**: crossing a network. TLS and VPNs protect it.
- **In use**: in memory while a program works on it, decrypted. Access control, clearing memory after use and a **secure enclave**, memory even the server's administrators can't read, protect it.

Security basics taught at rest and in transit; in use is new.

## Example

A vet clinic's billing program charges a client's card. The card number is encrypted in the clinic's database, but to send the charge the program decrypts it and holds it in memory for a moment.

For that moment the card number is **in use**: readable to anyone who can read the program's memory, whatever the database's encryption.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The state of decrypted data written to a swap file |
| 2 | Protecting data in use from the people who run the servers |
| 3 | Structured against unstructured data |

Item 1: at rest is the only right pick: the swap file is on a disk, so its copy is stored data, whatever state it was in before. In use is the tempting trap (where the addresses came from, not where they are); in transit means crossing a network; a swap file is still stored data, however briefly. Item 2: a secure enclave is the only right pick: the gap is the decrypted addresses in the service's memory, which TLS, disk encryption and a longer database key don't touch. Item 3: the mailbox is the only right pick: it's unstructured, so names hide in sentences, photos and scans; encryption at rest doesn't stop an authorised search, and a name in one column is easy to find.
