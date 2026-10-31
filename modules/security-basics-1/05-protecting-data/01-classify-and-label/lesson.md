+++
key = "classify-and-label"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(restricted(\s+(level|data|information|class(ification)?))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "a driver's licence proves who someone is. Which row covers that kind of document?"
+++
# Classify and label data

## Concept

Not all data needs the same protection. **Classification** sorts data into levels by how much harm its exposure would cause. The **data owner**, the person accountable for that data, decides its level.

**Labelling** marks the data with its level (in a document's header, a file's name, a folder) so everyone handling it knows the rules. Each level has **handling rules**: who may see it, where it may be stored, whether it may be emailed.

Larkspur uses four levels, from least to most sensitive:

| Level | For example |
|---|---|
| **Public** | the tracking page, published prices |
| **Internal** | rosters, the staff newsletter |
| **Confidential** | contracts, customer lists, tender prices |
| **Restricted** | personal identity documents, bank and payroll details, health details |

You'll use these levels for the rest of the course.

## Example

A school uses three levels: Public, Staff only and Sensitive. Its newsletter for families is published on the school website.

Anyone may read it and no harm comes from that, so it's labelled **Public**.

## Try it

Larkspur keeps scans of its drivers' licences on file. Using Larkspur's levels in the **Concept** above, which level do the scans belong to?

Type the level, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be Restricted (ignoring capitals; also the Restricted level, It's restricted, and a short reason after it). Confidential fails: a driver's licence is a personal identity document, which Larkspur puts in its highest level.
