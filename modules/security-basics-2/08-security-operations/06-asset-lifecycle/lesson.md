+++
key = "asset-lifecycle"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what exactly does the maker stop doing at end of support?"
+++
# Know what you have

## Concept

You can't protect what you don't know you have. An **asset inventory** lists every device, system and piece of software, with its **owner** (who answers for it).

Each asset has a **life cycle**: buy, set up, use and maintain, retire and dispose (sanitising its data, as in **Protecting data**).

A key moment is **end of life** (or end of support): the maker stops releasing security fixes. The asset may run perfectly for years, but every weakness found after that date stays open for good. Plan to replace it before then; if it can't be replaced yet, isolate it and watch it closely.

## Example

A sports club's inventory shows its old membership laptop still in a cupboard, with nobody named as its owner.

Nobody has updated it in two years. The club names an owner, wipes the laptop properly and disposes of it: an **unowned asset** found and dealt with.

## Try it

The operating system on Larkspur's six loading-dock PCs reaches end of support next month. What's the risk?

- **(a)** no more security fixes for the PCs
- **(b)** the PCs stop turning on
- **(c)** the licence fees double

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: the PCs keep working, which is why the risk is easy to miss. c fails: end of support isn't about fees.
