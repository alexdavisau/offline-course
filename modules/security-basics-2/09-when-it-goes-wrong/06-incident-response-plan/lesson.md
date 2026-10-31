+++
key = "incident-response-plan"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "in a tabletop exercise, nothing real is touched."
+++
# The incident response plan

## Concept

An **incident response plan** is written before it's needed, so nobody has to invent it under pressure. It sets out:

- **roles**: who leads the response, and who makes the big decisions;
- **contacts**: staff, providers, insurers, police, regulators, with numbers that work when email doesn't;
- **communications**: who tells staff, customers and the media, and what;
- **evidence handling**: keep evidence unchanged, and record who handled it and when (the **chain of custody**);
- **legal notifications**: which laws require someone to be told, and how fast.

A plan nobody has practised fails on the day. It's tested with **exercises**: a **tabletop exercise** talks a scenario through around a table; a **functional exercise** (a drill) carries out the steps for real, such as restoring backups onto spare systems.

## Example

A vet clinic's staff restore last night's backup onto a spare computer, as the plan says, and time how long the booking system takes to come back.

Real systems, really restored: that's a **functional exercise**, not a talk-through.

## Try it

Which of these is a tabletop exercise at Larkspur?

- **(a)** Margaret, Tom, Kenji and Joy talk through a ransomware scenario around a table, step by step.
- **(b)** Tom restores real backups onto spare servers to time the recovery.
- **(c)** A red team attacks Larkspur's network.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: that's a functional exercise, like the Example's clinic. c fails: that's an attack exercise, not a test of the plan by talking it through.
