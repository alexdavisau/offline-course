+++
key = "ir-lifecycle"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(contain(ment|ing)?(\s+(it|the\s+incident|the\s+attack))?(\s*(,|and)?\s*eradication(\s*,?\s*and\s+recovery)?)?(\s+(stage|phase))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "he isn't removing the infection yet; he's stopping it spreading."
+++
# Responding to an incident

## Concept

**Incident response** has a widely used model, from NIST's incident response guide and used by the exam, with four stages in a loop:

1. **Preparation**: the plan, the people, the tools and the training, ready before anything happens.
2. **Detection and analysis**: noticing something is wrong, and working out what it is, how big it is and what it touches.
3. **Containment, eradication and recovery**: stop it spreading (**contain**), remove the cause (**eradicate**), and bring systems back safely (**recover**).
4. **Post-incident activity**: the **lessons-learned** review. What happened, what worked, what to change, fed back into preparation.

Contain before cleaning up. NIST's 2025 revision maps the same work onto its Cybersecurity Framework's six functions; the four stages still give the order.

## Example

A library's monitoring flags a staff PC sending large amounts of data at night. The IT officer looks at the logs, finds which PC it is and confirms it's copying the member database, and tells the manager how many records are involved.

Working out what is happening and how big it is: that's **detection and analysis**.

## Try it

Tom unplugs an infected laptop from Larkspur's network so the infection can't spread. Which stage of incident response is that?

Type the stage, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be containment (also accepted, ignoring capitals: contain, containing, containment stage, containment, eradication and recovery, It's containment, and a short reason after it). Detection and analysis fails: that's the Example's library working out what's happening. Eradication and recovery alone fail: nothing has been removed or restored yet.
