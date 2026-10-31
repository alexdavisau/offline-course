+++
key = "governance-check"
work_area = "answer"
project = true
builds_on = ["laws-and-regulations", "policies-standards-procedures", "due-care-due-diligence", "code-of-ethics", "key-metrics"]

[check]
type = "answers"

[[check.items]]
label = "The policy (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which extract states broad intent and was approved by leadership?"

[[check.items]]
label = "The standard (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?e\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which extract sets a specific, measurable requirement?"

[[check.items]]
label = "The procedure (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which extract gives numbered steps?"

[[check.items]]
label = "The guideline (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which extract is only a suggestion?"

[[check.items]]
label = "The one set by law, not by Larkspur (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?d\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which extract could Larkspur not decide to drop?"

[[check.items]]
label = "Leavers' accounts closed on their last day, as a percentage (a whole number)"
expected = "75"
match = "number"
hint = "divide 39 by 52, then multiply by 100."

[[check.items]]
label = "Stretch: the duty that hiding a breach most directly fails"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(protect(ing)?\s+(the\s+)?(society|public)(\s+and\s+the\s+common\s+good)?|look(ing)?\s+after\s+(the\s+)?(society|public)|society|public|canon\s+(1|one)|first\s+canon|common\s+good)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "who is harmed if affected people are never told?"
optional = true
+++
# Project: governance check

## Concept

This is the chapter's project. There's no new idea in it. Tom is tidying Larkspur's security documents before an audit. You'll sort five extracts, work out one metric, and answer one question about professional duty.

## Example

One extract from a sports club's documents:

"Every coach must hold a current first-aid certificate."

It's a specific requirement that everyone must meet, set by the club itself, so it's a standard:

| Box | Answer |
|---|---|
| Extract p | standard |

## Try it

Five extracts from Larkspur's documents:

- **(a)** "Staff may find a password manager helpful."
- **(b)** "To retire a laptop: 1. back it up; 2. wipe it; 3. record its serial number."
- **(c)** "Larkspur protects customer and staff information and expects every employee to handle it with care. Approved by the managing director."
- **(d)** "Tell the affected people and the regulator about an eligible data breach."
- **(e)** "Passwords are at least 15 characters long."

Fill in the boxes. For the first five, type the letter of the extract.

The last required box: of the 52 people who left Larkspur this year, 39 had their accounts closed on their last day. What percentage is that? Type it as a whole number.

**Stretch goal:** if someone asked Tom to drop extract (d) so a breach wouldn't have to be reported, which duty from the Code of Ethics would that most directly fail: protecting society, or helping the profession grow? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Sort the extracts by their wording: broad intent with leadership approval, a measurable must, numbered steps, or a "may". One extract isn't Larkspur's choice at all.

## Check

Six required boxes and one stretch, each matched on its own:

- the policy: c;
- the standard: e;
- the procedure: b;
- the guideline: a;
- the one set by law: d;
- leavers closed on time: 75 (39 ÷ 52 × 100; also 75%, 75.0);
- stretch: protecting society (also the public, protecting the public, society, protect society, looking after society); helping the profession grow fails; canon 1, the first canon and the common good are accepted too.

Letter boxes accept (c), c), extract c, It's c and a reason after the letter; any other letter fails. It draws on: Laws and regulations; Policies, standards, procedures and guidelines; Due diligence and due care; A code of ethics; and Measuring security.
