+++
key = "ai-attack-surface"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Ana lists the parts of Larkspur's new support bot for Rosa:

| Part | What it is |
|---|---|
| Model | from its publisher, in May |
| System prompt | written by Ana |
| Tracking data | scan events from handhelds |
| Delivery notes | PDFs customers attach |
| Refund tool | raises refunds for staff |

The bot reads each delivery note in full when a customer asks about it, and looks up the parcel's scan events. A refund it raises waits for a member of staff to approve it.

A customer wants the bot to raise a refund it shouldn't. Which part lets them put their own words in front of the model, without breaking into anything?"""
hint = "the question is who can write into each part, not which part matters most."

[[check.items.options]]
text = "the system prompt, which decides what the bot does"
why = "It does steer the bot, but only Ana writes it. A customer can't change it without breaking in."

[[check.items.options]]
text = "the refund tool, since a refund is what they want"
why = "The refund is the prize, not the way in: the customer can't write into the tool, only try to make the bot use it."

[[check.items.options]]
text = "the delivery notes, since customers write them"
correct = true
why = "A customer writes the PDF, and the bot reads every word of it: anything hidden in it reaches the model."

[[check.items.options]]
text = "the tracking data, which the bot looks up"
why = "The bot does read it, but the depots' handhelds write it, not customers."
+++
# The AI attack surface

## Concept

**AI usage fundamentals** covers using an assistant safely. This chapter treats AI systems as targets.

An app built on a **large language model (LLM)** has several parts, and each is part of its attack surface:

- **training data**, and any tuning data added later, which shaped the model;
- **the model**: a file of learned numbers (its **weights**), often downloaded;
- **the system prompt**: the app's own instructions to the model;
- **retrieved documents**: pages, files and records it looks up while answering;
- **tools**: actions it can take, such as sending email or running code;
- **outputs**: what it writes, which people or other systems may act on;
- **the chat session**: the conversation, and the token or link that opens it.

The model reads all the text it's given as one stream, so ask of each part: who can put words into it?

## Example

A council's chatbot writes its answers straight into its web page. A resident asks it to repeat some text that holds a `<script>` tag, and the page runs that script for the next visitor too.

The weak part is the **outputs**: the page trusted whatever the model wrote.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The delivery notes are the only right pick: customers write them, and the bot reads each one in full, so words hidden in a note reach the model. The system prompt is the tempting trap (it steers the bot, but only Ana writes it). The refund tool is what the customer is after, not a way to put words in. The tracking data is read by the bot, but written by the depots' handhelds.
