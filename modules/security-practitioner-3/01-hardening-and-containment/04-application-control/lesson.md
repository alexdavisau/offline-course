+++
key = "application-control"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The dock PCs should run two programs and nothing else: the scanner app and the web browser. Both makers sign their programs, the scanner app updates itself every month, and staff can save files in both programs' folders.

Sam drafts four rule sets. Which one fits?"""
hint = "what happens to each rule set on the day the scanner app updates itself?"

[[check.items.options]]
text = "a block list of every malware family found on Larkspur's PCs this year"
why = "A block list stops only what someone has already seen; anything new runs."

[[check.items.options]]
text = "an allow list of the two programs' folders"
why = "A path rule runs anything placed in that folder, so a download saved there would run."

[[check.items.options]]
text = "an allow list of the two programs by their exact file hashes"
why = "Exact, but every monthly update changes the scanner app's hash, so the update would be blocked until someone edits the list."

[[check.items.options]]
text = "an allow list of the two programs by their publishers' certificates"
correct = true
why = "Only programs signed by those two makers run, and the signed monthly updates keep running without a change to the list."

[[check.items]]
label = "Item 2"
question = """Lucia in accounts opens invoices from new suppliers every week, as PDF and spreadsheet attachments. Last month one carried malware that worked through the spreadsheet program's macros.

Her PC already has an application allow list, and the spreadsheet program is on it. What protects her best?"""
hint = "the attack ran inside a program the allow list already trusts."

[[check.items.options]]
text = "a tighter allow list, since malware isn't on the list and can't run"
why = "The malware ran as macros inside the spreadsheet program, which the list allows. An allow list stops new programs, not a bad file inside an allowed one."

[[check.items.options]]
text = "open each attachment in a sandbox, a throwaway virtual machine"
correct = true
why = "Whatever the file does happens in an isolated copy that is wiped afterwards, so it can't reach her PC or the network."

[[check.items.options]]
text = "an antivirus scan of each attachment before she opens it"
why = "Antivirus catches known malware; last month's was new enough to get through."

[[check.items.options]]
text = "a block list holding last month's sender's address and file name"
why = "The next attacker will use another address and name."
+++
# Application control and sandboxing

## Concept

**Application control** decides which programs may run on a device. With an **allow list** (part 1's **Technical implications of a change** named the idea) only listed programs run; with a **block list** everything runs except what's listed, so it stops only what someone has already seen.

A rule can name a program by:

- **path**: easy, but anything copied into an allowed folder runs, so never allow a folder users can write to;
- **hash**: one exact file; every update changes it;
- **publisher signature**: anything that maker signs, updates included.

An allow list stops new programs, not a harmful file opened by an allowed one.

**Sandboxing** runs something untrusted in isolation (a browser tab, an attachment opened in a throwaway virtual machine), so whatever it does can't reach the real system. **Agents and code execution** walled an AI agent off the same way.

## Example

A sports club's PCs run anything except the programs on a block list of known malware. Last week a volunteer opened an email attachment holding a password stealer released the day before. It wasn't on the list yet, so **it ran**: a block list only knows what someone has already seen.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Which kind of allow-list rule survives monthly updates |
| 2 | An attack through an allowed program |

Item 1: an allow list by the publishers' certificates (publisher signature) is the only right pick: only signed programs from those makers run, and signed updates keep running. Hashes are the tempting trap (exact, but each update breaks them); a folder staff can save in lets anything run; a block list stops only known malware.

Item 2: a sandbox (a throwaway virtual machine) is the only right pick: the file's actions stay in an isolated copy that is wiped. A tighter allow list is the tempting trap (the malware ran as macros inside an allowed program); antivirus misses new malware; a block list of one sender and file name stops only a repeat.
