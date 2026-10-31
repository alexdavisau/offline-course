+++
key = "red-blue-purple"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(purple(\s+team(ing|s)?)?(\s+(exercise|test))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the two sides are working together here, not against each other."
+++
# Red, blue and purple teams

## Concept

Security exercises name their teams by colour:

- The **red team** plays the attacker. It tries to reach a goal without being caught, usually without the defenders being told in advance.
- The **blue team** defends: it watches, detects and responds, as it does every day.
- A **purple team** exercise has red and blue **work together**: the attackers share each move as they make it, and the defenders check whether they saw it and tune their alerts on the spot.

Red against blue tests how good the defence really is. Purple is quicker at improving it.

## Example

A council hires testers to try to reach its rates database without warning anyone. The council's IT staff aren't told; afterwards the testers report which of their steps were noticed.

Attackers working unannounced against the defence: that's a **red team** exercise.

## Try it

In an exercise at Larkspur, the attackers show each technique to Tom's defenders straight away, so the defenders can tune their alerts as they go. What kind of exercise is that?

Type the colour or its name, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be purple (also accepted, ignoring capitals: purple team, purple teaming, purple team exercise, It's purple, and a short reason after it). Red fails: that's the Example's unannounced attack. Blue fails: the defenders alone.
