+++
key = "risk-register"
work_area = "answer"
project = true
builds_on = ["likelihood-and-impact", "score-a-risk", "risk-lifecycle", "treat-the-risk", "controls-by-kind", "controls-by-purpose", "residual-risk", "defence-in-depth"]

[check]
type = "answers"

[[check.items]]
label = "Risk 1 score (a whole number)"
expected = "15"
match = "number"
hint = "possible and severe: find each number on the scale, then multiply."

[[check.items]]
label = "Risk 2 score (a whole number)"
expected = "8"
match = "number"
hint = "likely and minor: find each number on the scale, then multiply."

[[check.items]]
label = "Risk 3 treatment"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(avoid(ance|ing)?|avoid\s+it|avoid\s+the\s+risk)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Margaret isn't adding a control or buying insurance. What happens to the activity itself?"

[[check.items]]
label = "Risk 4 control kind"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(physical(\s+control)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what is a fence made of?"

[[check.items]]
label = "Risk 4 control purpose: preventive, detective or corrective?"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(prevent(ive|ative|ion)(\s+control)?|prevent)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "does the fence notice a theft, or stop it happening?"

[[check.items]]
label = "Risk 1 residual score (a whole number)"
expected = "9"
match = "number"
hint = "keep the likelihood, use the new impact, then multiply."

[[check.items]]
label = "Stretch: Risk 2's band"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((in|within)\s+the\s+)?(medium|moderate|med)(\s+(risk|band|rating|level))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "look up the score in the bands under the scale."
optional = true
+++
# Project: Larkspur's risk register

## Concept

This is the chapter's project. There's no new idea in it. A **risk register** is the list where an organisation records its risks, their scores, and what it's doing about each. You'll fill in part of Larkspur's.

## Example

One line from a bakery's register:

"Spoiled stock if the cool room fails: likely, moderate. The bakery fits a temperature alarm that texts the owner."

The alarm notices a problem rather than stopping it, so its purpose is detective:

| Box | Answer |
|---|---|
| Alarm's purpose | detective |

## Try it

Larkspur's scale, as before:

| Likelihood | | Impact | |
|---|---|---|---|
| 1 | rare | 1 | negligible |
| 2 | unlikely | 2 | minor |
| 3 | possible | 3 | moderate |
| 4 | likely | 4 | major |
| 5 | almost certain | 5 | severe |

Score = likelihood × impact. Bands: **low** 1 to 6, **medium** 8 to 12, **high** 15 to 25 (7, 11, 13 and 14 can't occur).

Four risks from Larkspur's register:

- **Risk 1**: ransomware on the booking system. Rated "possible" and "severe".
- **Risk 2**: a laptop left in a taxi. Rated "likely" and "minor".
- **Risk 3**: an old fax-to-email gateway that nobody uses any more. Margaret decides to switch it off for good.
- **Risk 4**: stock theft at night. The proposed control is a fence, with a gate locked after hours.

Later, Larkspur sets up offline backups for the booking system. They cut Risk 1's impact from severe to moderate; its likelihood doesn't change.

Fill in the boxes. Type scores as whole numbers and the others as one word.

**Stretch goal:** which band is Risk 2 in? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Turn each rating word into its number before you multiply. For the residual score, change only the part the backups affect.

## Check

Six required boxes and one stretch, each matched on its own:

- Risk 1 score: 15 (possible 3 × severe 5);
- Risk 2 score: 8 (likely 4 × minor 2);
- Risk 3 treatment: avoid (also avoidance, avoiding, avoid it; accept and reduce fail);
- Risk 4 control kind: physical (also a physical control);
- Risk 4 control purpose: preventive (also preventative, prevent, prevention; detective fails);
- Risk 1 residual: 9 (possible 3 × moderate 3);
- stretch: medium (also moderate, med).

Word answers ignore capitals and may be followed by a short reason. It draws on: How likely, and how bad; Score a risk on Larkspur's scale; Risk management goes round; Four ways to treat a risk; Technical, administrative and physical controls; Preventive, detective and corrective controls; Residual risk: what's left; and Defence in depth.
