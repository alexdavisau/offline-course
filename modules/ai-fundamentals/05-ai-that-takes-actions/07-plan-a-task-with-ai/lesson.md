+++
key = "plan-a-task-with-ai"
work_area = "answer"
project = true
builds_on = ["answers-or-actions", "only-the-access-it-needs", "approve-with-care", "good-fits", "trusted-context", "when-it-goes-wrong"]

[check]
type = "answers"

[[check.items]]
label = "Access the agent needs (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "compare what each option can reach with what the job needs."

[[check.items]]
label = "The step that needs a person (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "who reads what goes to a customer before it is sent?"

[[check.items]]
label = "Guideline the password plan breaks (a whole number from 1 to 4)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((guideline|rule|number|no\.?|#)\s*)?(0?3(\.0+)?|three)\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "what exactly is Daniel planning to type into the agent's instructions?"

[[check.items]]
label = "Trusted context for the reply (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "which source is current for this customer's order and kept by Bramble?"

[[check.items]]
label = "First thing to do if it emails the wrong customer (a word)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(stop(ping)?(\s+(it|the\s+agent|everything|the\s+emails?|sending|it\s+from\s+sending(\s+more)?))?(\s+(now|immediately))?|halt(\s+(it|the\s+agent))?|disable(\s+(it|the\s+agent))?|pause(\s+(it|the\s+agent))?|(turn|switch|shut)\s+(it\s+|the\s+agent\s+)?off|(turn|switch|shut)\s+off(\s+the\s+agent)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*|\s+(so|first)\b.*)?'''
hint = "what stops it making the problem bigger while you work?"

[[check.items]]
label = "Stretch: the step straight after that (a word or two)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|answer:?|that[’']?s)\s+)*(.{0,20}\b)?(check(ing)?|review(ing)?|investigat(e|ing)|inspect(ing)?|audit(ing)?|assess(ing)?|identify(ing)?|determin(e|ing)|see(ing)?|find(ing)?(\s+out)?|work(ing)?\s+out|look(ing)?)\b.{0,50}'''
optional = true
hint = "you can't fix what you haven't found."
+++
# Project: plan a task with AI

## Concept

This is the chapter's project. There's no new idea in it. You'll plan an agent's job for Bramble, using what the chapter taught.

Bramble's four AI guidelines, for reference:

1. Use only Bramble's approved assistant for work.
2. Never put customers' personal information into it.
3. Never put passwords, keys or access codes into it.
4. A person checks and owns anything that goes to a customer or decides something about a person, and says when AI helped write it.

This is also the end of the course. You have seen how assistants work, how to ask, how to check, how to stay safe and how to keep control of one that acts.

## Example

A different organisation. A gym has an agent that answers "what time does the pool open?" messages. It follows four rules numbered like the ones above: 1 approved assistant only, 2 no members' personal information, 3 no passwords or keys, 4 a person checks what goes to a member.

The agent could be given these accesses:

- **(p)** Every system the gym runs, in case it needs one.
- **(q)** The pool timetable and the ability to save draft replies.
- **(r)** The members' database and permission to send as the manager.

The front desk also considers pasting a member's name and phone number into the assistant to help word a reply.

| Box | Answer |
|---|---|
| Access it needs | q |
| Guideline that applies to the pasting | 2 |

The timetable and drafts are all the job needs, and a member's name and number are personal information.

## Try it

**Daniel Okafor**, Bramble's customer service lead, wants an agent to answer routine "Where's my order?" emails. It will find the order and draft a reply with its status.

**1. Access.** Which should it have?

- **(a)** Full access to every staff mailbox, the order system and the payments system, so it never gets stuck.
- **(b)** Read access to order status, and the ability to save drafts in the customer-service inbox only.
- **(c)** Read and change access to the whole order system, and permission to send as any staff member.

**2. Person.** Which step needs a person?

- **(a)** Looking up where the order is up to.
- **(b)** Writing a first draft of the reply from the order's status.
- **(c)** Reading each reply before it is sent.

**3. Guideline.** Daniel plans to put the customer-service mailbox's password into the agent's instructions so it can log in. Which guideline applies? Type a whole number from 1 to 4.

**4. Trusted context.** What should the reply be based on?

- **(a)** The order's current status and courier update, taken from Bramble's order system.
- **(b)** The agent's general knowledge of how long deliveries usually take.
- **(c)** Last year's replies to similar emails, copied as a guide.

**5. First step.** If the agent emails the wrong customer, what is the very first thing to do? Type a word.

**Stretch goal:** what is the step straight after that? Type a word or two. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Take the boxes one at a time. For each ask: what does this one job need, and what could go wrong if the agent had more? Then look back at the order of steps in the last lesson.

## Check

Five required boxes and one stretch, each matched on its own, ignoring capitals:

- access: b (also (b), b), option b, It's b, I think b, and b followed by a reason);
- the step that needs a person: c;
- guideline: 3 (also "three", "guideline 3", "rule 3", "it's 3", "3, no passwords"; 1, 2, 4 and "3 and 4" fail);
- trusted context: a;
- first step: stop (also stop it now, stop sending, stop the agent, halt it, disable it, pause, turn it off, switch it off, and any of them followed by a reason; "stop and report" fails);
- stretch: a word or two naming checking what it changed ("check", "check what it changed", "investigate", "find out what it sent"); the box is optional and only loosely checks the idea.

It draws on: Answers or actions; Only the access it needs; Approve with care; Good fits and poor fits; Trusted, current context; and When it goes wrong.
