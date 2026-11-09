+++
key = "ai-in-operations"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A SIEM add-on watches each account's sign-ins for two weeks: the hours, the depots and the devices. From then on it scores every new sign-in by how unlike that account's own history it is, and flags the highest scores.

Which AI capability is this?"""
hint = "is it saying what will happen next, or how far this sign-in is from what that account does?"

[[check.items.options]]
text = "an AI-augmented baseline: each account's usual pattern, learned first"
correct = true
why = "It learns what's normal for each account, then measures each new sign-in against it. That's an AI-augmented baseline, the AI form of anomaly detection."

[[check.items.options]]
text = "predictive analysis: a forecast of when each account will sign in next"
why = "A forecast predicts a future value, such as when a disk will fill. This scores each sign-in as it happens against what the account normally does."

[[check.items.options]]
text = "agentic AI: a tool that locks an account as soon as its score is high"
why = "It flags; it takes no action of its own. An agentic tool would act, for example by locking the account."

[[check.items.options]]
text = "a chatbot: an assistant analysts question about any account's sign-ins"
why = "A chatbot answers questions put to it. This runs on every sign-in without anyone asking."

[[check.items]]
label = "Item 2"
question = """Sam's capacity tool reads two years of the Sydney file server's disk use and warns that, at the current rate, its disk will be full in about six weeks, in mid-December.

Which AI capability is this?"""
hint = "the disk isn't behaving oddly today. What is the tool telling Sam about?"

[[check.items.options]]
text = "an AI-augmented baseline: the file server's normal disk use, learned"
why = "Nothing is out of the ordinary today: the disk is filling at its usual rate. The tool says when that rate ends in a full disk."

[[check.items.options]]
text = "agentic AI: a tool that orders and fits a larger disk all by itself"
why = "It warns Sam; it doesn't act."

[[check.items.options]]
text = "predictive analysis: the trend so far, carried forward to a date"
correct = true
why = "It projects two years of growth forward to a date the disk fills. That's predictive analysis."

[[check.items.options]]
text = "a chatbot: answers Sam's questions about disk space in plain words"
why = "Nobody asked it a question: it warned Sam from the data."

[[check.items]]
label = "Item 3"
question = """Tom is trying an agentic assistant on reported phishing emails. For each report it can move the matching emails into a quarantine folder they can be released from, block the sender's domain at the mail gateway for a set time, delete the reported copy from the reporter's mailbox, and delete the matching emails from every mailbox.

Which step should still wait for a person to approve it?"""
hint = "which step would do real harm if the assistant got the match wrong, and couldn't be taken back?"

[[check.items.options]]
text = "moving the matching emails to a quarantine folder it can release later"
why = "It reaches every mailbox, but nothing is lost: a wrong match is released from quarantine in a click. Wide but reversible, so it can go ahead and buy the analyst time."

[[check.items.options]]
text = "deleting the matching emails from all 260 staff mailboxes in one go"
correct = true
why = "It acts on every mailbox at once and can't be taken back: a wrong match deletes real mail, such as a Hollin order, from everyone. Quarantine does the same job reversibly, so this is the step for a person to confirm."

[[check.items.options]]
text = "blocking the sender's domain at the mail gateway for the next 24 hours"
why = "A wrong block holds up one domain's mail for a day, then lifts by itself: narrow, and it undoes itself."

[[check.items.options]]
text = "deleting the one reported copy from the reporter's own mailbox"
why = "It can't be undone, but it's one email in one mailbox, which the reporter has already flagged as unwanted: narrow enough to go ahead."
+++
# AI in operations

## Concept

AI tools now run inside security operations, with four **capabilities**:

- a **chatbot** answers questions in plain words, such as "how do I reset an MFA token?";
- **agentic** AI acts: it takes steps towards a goal by using tools, such as looking things up, updating a ticket or changing a setting;
- **predictive analysis** forecasts from past data: when a disk will fill, which week alerts will peak;
- an **AI-augmented baseline** learns what's normal for each user, device or system and flags what doesn't fit, rather than one fixed rule for everyone.

The more an AI tool can do, the more a mistake costs. Keep a **person in the loop**: let it look things up and draft freely, but have someone approve any action that is risky, wide or can't be undone. AI threats themselves, such as prompt injection, are the subject of **AI threats**.

## Example

A dental practice's booking assistant answers patients' questions about opening hours (a chatbot). It may also move an appointment, but only after the patient confirms the new time, and it can't cancel one: cancelling waits for the receptionist.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Scoring each sign-in against the account's history |
| 2 | The file server's disk filling in six weeks |
| 3 | The phishing step that waits for a person |

Item 1: an AI-augmented baseline is the only right pick: it learns each account's normal and flags departures. Predictive analysis is the tempting trap, but nothing is forecast.

Item 2: predictive analysis is the only right pick: a date projected from the trend. An AI-augmented baseline is the tempting trap, but nothing is out of the ordinary today.

Item 3: deleting the emails from every mailbox is the only right pick: wide and irreversible. The tempting traps each change something, but are either reversible (the quarantine, the 24-hour block) or narrow (the reporter's one copy).
