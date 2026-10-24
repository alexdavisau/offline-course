+++
key = "only-the-access-it-needs"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "work out what the task needs, then pick the option that goes no further than that."
+++
# Only the access it needs

## Concept

An agent can only reach what it has been given access to. So give it the **least access** the task needs, for as long as the task needs it.

In practice that means:

- one calendar or folder, not everything;
- view-only if it only has to look, edit only if it has to change something;
- for this week or this job, then switch it off.

Extra access is a risk you carry for nothing. If the agent makes a mistake, or is misled by hidden instructions in something it reads, it can only affect what it was allowed to reach.

## Example

A vet clinic sets up an agent to send appointment reminders. It gets read access to tomorrow's bookings and permission to send from the clinic's reminders address.

It does not get the clients' full records or the billing system, because reminders don't need them.

## Try it

**Mia Russo** is setting up an agent to book visits by area managers to Bramble's stores. This month it only has to add visits to the shared store visits calendar.

What access should she give it?

- **(a)** Edit access to the shared store visits calendar only, for this month's visit bookings.
- **(b)** Access to Mia's whole mailbox, calendar and shared drive, in case it needs something else.
- **(c)** Admin access to Bramble's calendar and email systems, so it never gets blocked.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a or I think a, and a followed by a reason). b fails: "in case" is how access grows past what the task needs. c fails: avoiding being blocked is a convenience, not a need, and admin rights are the widest access there is.
