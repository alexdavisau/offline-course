+++
key = "plausible-not-true"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|my\s+answer\s+is|answer:?|i\s+think(\s+it[’']?s)?|i[’']?d\s+say(\s+it[’']?s)?)\s+)?(option\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "a confident, detailed answer tells you how it was written. Does it tell you anyone checked it?"
+++
# Fluent is not the same as true

## Concept

An assistant's answer can read well, sound sure and still be wrong.

Because it writes what *fits*, it can produce a made-up answer that looks real: a figure, a quote, a name, a source. A made-up but plausible answer is called a **hallucination**.

It usually comes with no warning. The assistant doesn't flag the invented part, and precise details (an exact figure, a report title, a date) make it look more trustworthy, not less.

So treat confidence and detail as style, not as evidence. Until you've checked it, a specific claim is a claim to check.

## Example

A gym manager asks an assistant for research on short stretching breaks.

It replies with a study title, two author names, a year and a one-line finding. It reads like a real citation.

When she searches for it, no such study exists. The assistant wrote a reference that *looked* like the ones it had seen. That's a hallucination.

## Try it

**Grace Liu**, a finance analyst, asks the assistant for the industry average return rate for homewares. It answers with a precise percentage and the title of a report, in a calm, sure tone.

What should Grace assume until she checks?

- **(a)** It's probably right, because it named a specific report, and real reports have titles like that.
- **(b)** It's probably right, because the assistant didn't say it was unsure.
- **(c)** It may be invented. She should confirm both exist.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, C, and c followed by a reason). a and b fail: both treat a named source, or a sure tone, as evidence of accuracy.
