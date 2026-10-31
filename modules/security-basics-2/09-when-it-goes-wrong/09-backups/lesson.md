+++
key = "backups"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the backup drive was scrambled because the ransomware could reach it."
+++
# Backups that survive

## Concept

A good backup survives whatever destroyed the original. The **3-2-1 rule**:

- **3** copies of the data (the original and two backups),
- on **2** different kinds of storage,
- with **1** copy off site.

Add one copy that is **offline** or **unchangeable** (it can't be edited or deleted for a set time). Ransomware scrambles everything it can reach, including connected backup drives.

**Test restores** regularly: an untested backup is a hope, not a plan.

Back up **configurations** too, and for AI systems, the **models and datasets**: retraining from scratch can take weeks. A model that quietly gets worse as the world changes (**model drift**) is a continuity risk as well.

**Redundancy** (spare hardware, automatic failover) keeps things running, but it copies mistakes and deletions instantly. It isn't a backup.

## Example

A sports club keeps its membership records on a laptop, copied nightly to an external drive in the clubhouse. A fire destroys the clubhouse.

The laptop and the drive were in the same building, so both are lost. The club had **no off-site copy**.

## Try it

Ransomware scrambled everything Larkspur's file server could reach, including its always-connected backup drive. What was missing?

- **(a)** a copy that was offline or couldn't be changed
- **(b)** more frequent backups
- **(c)** a bigger backup drive

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: more frequent copies to the same connected drive would all be scrambled too. c fails: size doesn't matter if the drive can be reached.
