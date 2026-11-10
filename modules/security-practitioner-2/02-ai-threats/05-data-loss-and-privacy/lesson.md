+++
key = "data-loss-and-privacy"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """An hour ago Ana pasted `booking.yaml` into a free public chatbot to find a bug. The file held the booking API's live key, `lsk_live_` and 24 more characters. She has since deleted the conversation.

What should happen next?"""
hint = "where is the key now, and can Ana get it back?"

[[check.items.options]]
text = "nothing more: deleting the conversation removed the key"
why = "Deleting her copy of the chat doesn't recall what the service already received, and may keep."

[[check.items.options]]
text = "ask the chatbot to forget the key it was shown"
why = "A request in the chat can't reach whatever the service stored, and nobody can check that it worked."

[[check.items.options]]
text = "check whether the chatbot repeats the key to anyone"

[[check.items.options]]
text = "rotate the key now, and report it as data loss"
correct = true
why = "The key left Larkspur's control when it was pasted. Only a new key makes the old one useless."

[[check.items]]
label = "Item 2"
question = """A customer's browser has a malicious extension. It copies the token that keeps her signed in to her chat with the support bot, and sends it away.

From another address, someone uses it to read her conversation, notes her delivery address and asks the bot to send her parcel to a pick-up point instead.

What happened?"""
hint = "did the bot do anything it wouldn't do for her? Then how did the stranger get in?"

[[check.items.options]]
text = "session hijacking, with the stolen token"
correct = true
why = "The token let a stranger into her conversation as her: everything they read and asked came through her chat session."

[[check.items.options]]
text = "data loss: the bot leaked her address to a stranger"
why = "The bot showed her address to what looked like her own session. The fault is the stolen token, not the bot's answer."

[[check.items.options]]
text = "direct prompt injection by the person who took over"

[[check.items.options]]
text = "privacy: the bot shared her address without consent"
why = "The bot showed her address to her own chat session, as it should. Someone else got in with her token: that's the attack."
+++
# Data loss and privacy

## Concept

- **Data loss**: confidential data leaving your control through an AI tool. Secrets or customer records pasted into a public chatbot, which may keep them and train on them; or a model repeating what it shouldn't, such as another user's details or text it memorised in training.
- **Privacy**: personal information used or shown beyond what people agreed to, in prompts, training data or answers.
- **Session hijacking**: someone takes over a chat session with a stolen session token or a shared conversation link, then reads the conversation and carries on as its owner.

Once a secret has been pasted, assume it's gone: deleting the chat doesn't recall it, so rotate it. Approved tools, data loss prevention (DLP) on prompts, short-lived session tokens and private-by-default links all cut the risk.

## Example

A vet clinic's receptionist asks a public chatbot to tidy a list of overdue clients, pasting their names, phone numbers and pets' conditions.

The clients agreed to the clinic using their details for appointments, not to an outside service receiving them: a **privacy** problem, as well as data loss.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | What to do after data loss (a live key pasted into a public chatbot, the chat since deleted) |
| 2 | Telling session hijacking from data loss (a stolen token opens a customer's chat session) |

Item 1: rotating the key and reporting it is the only right pick; "deleting removed it" is the tempting trap (the service already has the key), and asking the chatbot to forget it, or watching its answers for the key, can't undo the leak. Item 2: session hijacking is the only right pick; data loss is the tempting trap (the address did reach a stranger, but the bot showed it to what looked like the customer's own session); direct prompt injection fails, as nothing overrode the bot's instructions, and privacy fails, as the bot showed her address only to what it rightly took for her own session.
