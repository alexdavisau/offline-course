+++
key = "retention-and-sanitisation"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "after deleting or a quick format, is the data really gone from the drive?"
+++
# Keep it only as long as needed

## Concept

Data that's kept can leak, so organisations keep it only as long as it's needed. A **retention schedule** says how long each kind of record is kept, often set by law (tax records, for example).

When the time is up, or a device is being got rid of, the data must be **sanitised**: removed so it can't be recovered. In rising strength:

- **Clear**: overwrite the data with a proper wiping tool.
- **Purge**: stronger methods that defeat even laboratory recovery; for a solid-state drive, the drive's own secure erase.
- **Destroy**: physically shred or crush the storage.

A device leaving the organisation (sold, returned or recycled) needs **purge** or **destroy**. Deleting files, emptying the bin or a quick format usually removes only the pointers: on many drives the data stays and can be recovered with free tools. Record what was sanitised, how and when.

## Example

A library keeps paper membership forms for two years after a member leaves, as its retention schedule says. Each month, forms past their date go into a locked bin and are cross-cut shredded by a document destruction company, which gives a certificate.

The forms are kept only as long as needed, then **destroyed**, with a record.

## Try it

Larkspur is selling its old depot laptops. Which is enough to protect the data on them?

- **(a)** Delete the files and empty the bin.
- **(b)** A quick format.
- **(c)** A purge with a proper erase tool (such as the drive's own secure erase), with a record kept, or destroying the drive.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a and b fail: both can leave the data on the drive, recoverable with free tools. Laptops being sold leave Larkspur's control, so they need a purge or destruction.
