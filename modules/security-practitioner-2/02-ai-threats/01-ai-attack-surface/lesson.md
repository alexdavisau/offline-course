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
| Feedback form | ratings customers give |
| Refund tool | raises refunds for staff |
| Email tool | sends and forwards mail |

When a customer asks about a delivery note, the bot answers from it, and it looks up the parcel's scan events. Feedback goes to Ana each month; the bot never sees it. A refund the bot raises waits for a member of staff to approve it, and the email tool sends only what the bot writes.

A customer wants the bot to raise a refund it shouldn't. Which part lets them put their own words in front of the model, without breaking into anything?"""
hint = "two things decide it: who can write into the part, and whether the model ever reads it."

[[check.items.options]]
text = "the system prompt, which decides what the bot does"
why = "It does steer the bot, but only Ana writes it. A customer can't change it without breaking in."

[[check.items.options]]
text = "the refund tool, since a refund is what they want"
why = "The refund is the prize, not the way in: the customer can't write into the tool, only try to make the bot use it."

[[check.items.options]]
text = "the delivery notes, since the bot reads every word"
correct = true
why = "A customer writes the PDF, and the bot reads all of it: anything hidden in it reaches the model."

[[check.items.options]]
text = "the feedback form, since customers fill it in"
why = "Customers do write it, but only Ana reads it: the model never sees a word of it."
+++
# The AI attack surface

## Concept

The **AI usage fundamentals** course covers using an assistant safely; here AI systems are the target.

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

One question, four options. The delivery notes are the only right pick: customers write them, and the bot reads each one in full, so words hidden in a note reach the model. The system prompt is a tempting trap (it steers the bot, but only Ana writes it), and so is the feedback form (customers write it, but the model never reads it). The refund tool is what the customer is after, not a way to put words in.
