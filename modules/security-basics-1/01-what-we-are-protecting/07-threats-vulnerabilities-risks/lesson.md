+++
key = "threats-vulnerabilities-risks"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "can a broken lock cause harm by itself, or is it something a thief could use?"
+++
# Assets, threats, vulnerabilities and risks

## Concept

Four words that security uses all the time:

- An **asset** is anything of value to protect: information, a system, a building, people.
- A **threat** is anything that could cause harm: a criminal, a flood, a careless mistake.
- A **vulnerability** is a weakness a threat could use: an unpatched program (one missing its security updates), a door that doesn't lock, staff who've never been warned about scams.
- A **risk** is the chance and size of harm when a threat meets a vulnerability.

A threat with no vulnerability to use does little, and a vulnerability nobody threatens does little too. Risk arises where they meet, and that's why security work starts by finding both.

## Example

A bakery keeps its flour in a shed out the back. Thieves have been stealing from sheds along the street.

- The flour is the **asset**.
- The thieves are the **threat**: they could cause harm.
- The chance that thieves take the flour, and what it would cost the bakery, is the **risk**.

## Try it

A note in Larkspur's maintenance log reads: "The lock on the depot's back door is broken." Which is it?

- **(a)** a threat
- **(b)** a vulnerability
- **(c)** a risk

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: a broken lock can't cause harm by itself; a thief would be the threat. c fails: a risk is the chance and size of harm, which needs a threat as well.
