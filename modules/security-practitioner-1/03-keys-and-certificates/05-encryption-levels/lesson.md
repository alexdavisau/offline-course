+++
key = "encryption-levels"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Larkspur's database admins must keep the payroll database running, tune it and back it up, but they must not be able to read anyone's salary. Which level of encryption fits?"
hint = "the admins are already logged in to the running database. Which level stays locked for them?"

[[check.items.options]]
text = "full-disk encryption on the database server"
why = "The admins work on the running server, where the disk is already unlocked. Full-disk encryption only helps if the drive itself is taken."

[[check.items.options]]
text = "volume encryption on the disk holding the database"

[[check.items.options]]
text = "database-level encryption of the payroll database's files"
why = "The database decrypts its own files for anyone it lets in, and the admins are let in. It protects stolen files, not the data from its admins."

[[check.items.options]]
text = "record-level encryption of the salary field, with the key held by the payroll app"
correct = true
why = "The salary field stays encrypted inside the database. Only the payroll app holds its key, so the admins can run the database while every salary looks scrambled to them."
+++
# Levels of encryption

## Concept

Data at rest can be encrypted at several **levels**. Choose by who must not read what:

- **Full disk**: the whole drive. Protects a lost or stolen device; once it's running and unlocked, everything reads normally.
- **Partition** and **volume**: one part of a disk, or a logical drive that may span several disks.
- **File**: single files, each with its own key.
- **Database**: the database's files, decrypted by the database itself for anyone it lets in.
- **Record**: single rows, or single fields (a column such as a tax file number), decrypted only by whoever holds that key, often one application.

The whole-drive levels guard against someone who takes the hardware. The finer levels guard against people who can already log in.

## Example

A vet clinic's receptionist leaves a laptop on a train. The laptop holds a copy of the appointments database.

The clinic used **full-disk** encryption, so the finder sees only scrambled data: the laptop was off, the disk locked, and the password stayed with the receptionist. That's the threat full-disk encryption is for.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Record-level (field-level) encryption with the key in the payroll app is the only right pick. Full disk is the tempting trap (the admins use the running, unlocked server), and database-level encryption is the second (the database decrypts for its admins). Volume encryption fails for the same reason as full disk.
