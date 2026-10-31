+++
key = "handle-the-data"
work_area = "answer"
project = true
builds_on = ["classify-and-label", "masking", "retention-and-sanitisation", "encryption", "asymmetric", "hashing", "check-a-hash", "quantum-resistant", "data-and-ai-tools"]

[check]
type = "answers"

[[check.items]]
label = "Level for the payroll file"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(restricted(\s+(level|data|information|class(ification)?))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "bank details: find them in the levels table."

[[check.items]]
label = "Technique on the tracking page"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((data\s+)?mask(ing|ed)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the number is partly hidden, not locked or deleted."

[[check.items]]
label = "The key Kenji encrypts with"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?auditor[’']?s?\s+public(\s+key)?|their\s+public(\s+key)?|public(\s+key)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "only the auditor should be able to open it. Whose key, and which of the pair?"

[[check.items]]
label = "The file whose hash doesn't match"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(manifests-oct(\.csv)?)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "compare the last four characters of each pair too."

[[check.items]]
label = "Is emptying the bin enough? (yes or no)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|it[’']?s|it\s+is|that[’']?s|answer:?)[\s,]+)*(no\b|nope\b|not\s+(enough|really|at\s+all)\b).*'''
match = "regex"
hint = "after emptying the bin, is the data really gone from the drive?"

[[check.items]]
label = "Store passwords: encrypt or hash?"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(hash(ing|ed)?(\s+(them|it))?(\s+with\s+(a\s+)?salt)?|salted\s+hash(es|ing)?|salt(ed)?\s+and\s+hash(ed)?(\s+them)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the portal only needs to check a password, never read it back."

[[check.items]]
label = "Stretch: needs quantum-resistant protection most (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which will still need to be secret in twenty years?"
optional = true
+++
# Project: handle the data

## Concept

This is the chapter's project. There's no new idea in it. Six decisions come up at Larkspur this week about data. You'll pick the right protection for each.

## Example

One decision at a school:

The office keeps a spreadsheet of students' medical conditions. The school's top level is "Sensitive", for health details.

| Box | Answer |
|---|---|
| Level for the medical spreadsheet | Sensitive |

Look up the kind of data in the levels table, not how important the file feels.

## Try it

Larkspur's levels, as before:

| Level | For example |
|---|---|
| **Public** | the tracking page, published prices |
| **Internal** | rosters, the staff newsletter |
| **Confidential** | contracts, customer lists, tender prices |
| **Restricted** | personal identity documents, bank and payroll details, health details |

This week's decisions:

1. Which level is the payroll file with staff bank details?
2. The tracking page shows only the last three digits of a receiver's phone number. Which technique is that?
3. Kenji encrypts a file for the auditor with asymmetric encryption. Which key does he use?
4. Tom downloads three manifest exports and checks them against the published hashes:

```
Published
manifests-aug.csv  5e21c9d0…8a17
manifests-sep.csv  c4b07f3a…e2d5
manifests-oct.csv  81fa6b2e…4c93

Computed by Tom
manifests-aug.csv  5e21c9d0…8a17
manifests-sep.csv  c4b07f3a…e2d5
manifests-oct.csv  81fa6b2e…4c39
```

5. Twelve retired depot laptops are being sold. Is emptying each laptop's bin enough?
6. Larkspur's new staff portal must store staff passwords. Should it encrypt them or hash them?

Fill in a box for each decision.

**Stretch goal:** which needs quantum-resistant protection most: (a) the daily dock schedule, (b) 25-year lease contracts, or (c) last week's roster? Type the letter. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the hash list, compare the last four characters as carefully as the first eight. For the passwords, ask whether the portal ever needs to read a password back, or only to check one.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason:

- payroll level: Restricted;
- the technique: masking (also mask, data masking, masked);
- the key: the auditor's public key (also auditor's public key, their public key, public key, public); anything with private fails;
- the file that fails: manifests-oct.csv (with or without .csv);
- emptying the bin: no (also nope, not enough; yes fails);
- passwords: hash (also hashing, hashed, hash them, salted hash, salt and hash; encrypt fails);
- stretch: b.

It draws on every lesson in **Protecting data**: Classify and label data; Masking; Keep it only as long as needed; Encryption with one shared key; Encryption with a key pair; Hashing: a fingerprint for data; Check a hash; Preparing for quantum computers; and Data and AI tools.
