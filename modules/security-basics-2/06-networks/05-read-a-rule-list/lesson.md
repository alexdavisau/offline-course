+++
key = "read-a-rule-list"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((rule\s*(number\s+|no\.?\s*|#\s*)?)?(2|two)(\s*[,(—-]?\s*(the\s+)?deny(\s+rule)?\)?)?|second(\s+rule)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "stop at the first rule that matches."
+++
# Read a rule list

## Concept

Real rule lists are longer, but the method is the same. For each connection:

1. Start at rule 1.
2. Ask: does the **source** fit? The **destination**? The **port**? "any" fits everything.
3. If all three fit, stop: that rule decides. If not, go to the next rule.

Never skip ahead to a rule that looks more specific or more sensible. A later rule that would also match is never reached once an earlier one has matched. That's why the order of rules matters as much as the rules themselves.

## Example

A vet clinic's rules:

| Rule | From | To | Port | Action |
|---|---|---|---|---|
| 1 | staff | records server | 443 | allow |
| 2 | any | any | 21 | deny |
| 3 | any | any | any | deny |

A staff PC connects to the records server on port 443: rule 1 fits on all three counts, so **rule 1** decides.

## Try it

Five of Larkspur's rules:

| Rule | From | To | Port | Action |
|---|---|---|---|---|
| 1 | office | printer | 9100 | allow |
| 2 | any | any | 23 | deny |
| 3 | any | mail server | 25 | allow |
| 4 | office | any | 23 | allow |
| 5 | any | any | any | deny |

An office PC connects to a network switch on port 23. Which rule decides?

Type a rule number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Stop at the first rule whose source, destination and port all fit, even if a later rule seems to describe the connection better.

## Check

The answer must be rule 2 (also accepted, ignoring capitals: 2, two, rule two, rule number 2, rule 2 (deny), It's rule 2, and a short reason after it). 4 fails: rule 4 also matches, but rule 2 matches first, so rule 4 is never read. 1 fails (wrong destination and port); 5 fails (never reached).
