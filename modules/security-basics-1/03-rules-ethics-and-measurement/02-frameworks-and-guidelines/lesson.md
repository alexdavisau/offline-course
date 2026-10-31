+++
key = "frameworks-and-guidelines"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which one did the Concept say an independent auditor can certify you against?"
+++
# Frameworks: good practice, organised

## Concept

A **framework** is a structured, voluntary set of good practice. Nobody is forced to use one, but it saves inventing security from scratch. Four widely used:

- **NIST CSF 2.0**, from the US standards body, groups security into six functions: govern, identify, protect, detect, respond and recover.
- **ISO/IEC 27001** describes a security management system. An organisation can be **certified** against it by an independent auditor.
- The **CIS Controls** are a prioritised list of safeguards, so you know what to do first.
- **ASD's Essential Eight**, from the Australian Signals Directorate, is eight mitigation strategies, each with maturity levels to climb.

They overlap, and many organisations use more than one.

## Example

A small local council has no security program and wants a clear list of what to do first, in order.

The **CIS Controls** fit: a prioritised list of safeguards. The council isn't after a certificate, just a sensible order of work.

## Try it

Larkspur wants a certificate to show its customers that its security management meets an international standard. Which should it choose?

- **(a)** ISO/IEC 27001
- **(b)** NIST CSF 2.0
- **(c)** the Essential Eight

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: the NIST CSF is guidance to organise security, not a standard you're certified against. c fails: the Essential Eight is Australian and gives maturity levels, not an international certificate.
