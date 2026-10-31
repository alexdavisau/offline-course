+++
key = "logging-and-monitoring"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "think about putting lines from three different systems into one timeline."
+++
# Logging and monitoring

## Concept

A **log** is a system's record of events. A useful log line says **who** did **what**, **when**, from **where**, and the **outcome** (succeeded or failed).

Logs are only useful if someone can read them together:

- **Collect them in one place.** A **SIEM** (security information and event management) system gathers logs from many systems, so they can be searched together and related events **correlated** (linked).
- **Protect them from change.** Attackers delete logs to hide their tracks, so keep a copy they can't reach or edit.
- **Set every clock from one time source.**
- **Watch them.** Monitoring turns logs into **alerts**. Too many alerts and people stop reading them (**alert fatigue**); AI tools can help group and rank them, but a person still decides.

## Example

An attacker breaks into a council's file server and deletes its logs. But every log line was also sent, as it happened, to a central log store the attacker couldn't reach.

The council's investigators still see every step. The **central copy** saved the evidence.

## Try it

Why should every one of Larkspur's systems set its clock from one time source?

- **(a)** so events from different systems line up in the right order
- **(b)** to save disk space
- **(c)** to make sign-ins faster

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b and c fail: the clock doesn't change how much is stored or how fast anyone signs in. If clocks differ, a sign-in on one system can seem to come after the file it opened on another.
