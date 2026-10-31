+++
key = "threat-intelligence"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "intelligence is used twice: for what might come, and for what may already have happened."
+++
# Threat intelligence and frameworks

## Concept

**Cyber threat intelligence** is evidence about threats that helps you defend: addresses and domains attackers use, the files they leave behind, and the methods they follow. Signs that an attack has happened are called **indicators of compromise**.

Sources include government advisories (in Australia, ASD's ACSC; in the US, CISA), industry groups that share with each other, and security companies.

**Threat frameworks** give everyone the same words for attacker behaviour:

- **MITRE ATT&CK**: a public catalogue of attacker tactics and techniques.
- **The kill chain**: the stages of an attack, from scouting the target to acting on the goal.

Use intelligence two ways: block what it names, and search your logs for what already got through.

## Example

An advisory warns that a particular file name is used by attackers targeting schools. A school's IT officer searches the past month's logs and finds the file on one laboratory PC, three weeks old.

The advisory found an attack that had already **got through**.

## Try it

An advisory lists a domain that attackers are using to steal logins from freight companies. What's the best use of it at Larkspur?

- **(a)** block the domain, and search the logs for any past contact with it
- **(b)** ignore it: the advisory doesn't name Larkspur
- **(c)** ask staff to visit the domain to see if it looks familiar

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: freight companies are Larkspur's own sector. c fails: visiting the domain is exactly what the attackers want.
