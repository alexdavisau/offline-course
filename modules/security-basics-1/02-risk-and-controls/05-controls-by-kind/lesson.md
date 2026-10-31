+++
key = "controls-by-kind"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the training might happen on a computer, but what makes it happen every year?"
+++
# Technical, administrative and physical controls

## Concept

A **control** is anything that reduces a risk. Controls are sorted two ways. The first is by **kind**, meaning what the control is made of:

- **Technical** controls (also called **logical**): software and settings, such as passwords, encryption, firewalls and automatic updates.
- **Administrative** controls (also called **managerial**): rules and people processes, such as policies, training, background checks and approval steps.
- **Physical** controls: things you can touch, such as locks, fences, badge doors and guards.

To tell them apart, ask what does the work: a computer, a rule people follow, or something solid.

## Example

A library's computers ask for a password and lock themselves after ten idle minutes.

The work is done by software settings, so this is a **technical** control.

## Try it

Larkspur introduces a new rule: "Every staff member completes security training each year." Which kind of control is it?

- **(a)** technical
- **(b)** administrative
- **(c)** physical

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: the training may be online, but what does the work is a rule people follow. c fails: nothing physical is involved.
