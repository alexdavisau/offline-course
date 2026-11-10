+++
key = "business-case"
work_area = "answer"
project = true
builds_on = ["governance-documents", "risk-identification", "qualitative-and-quantitative", "sle-aro-ale", "exposure-factor", "bia-and-appetite", "control-value"]

[check]
type = "answers"

[[check.items]]
label = "SLE of a cold-room flood, in dollars"
match = "number"
expected = "80000"
hint = "one flood ruins a share of the stock: the stock's value times that share."

[[check.items]]
label = "ALE of cold-room flooding, in dollars"
match = "number"
expected = "20000"
hint = "once in 4 years is less than once a year. Turn it into a rate per year before you multiply."

[[check.items]]
label = "ALE with the raised racks, in dollars"
match = "number"
expected = "5000"
hint = "the racks change how much a flood ruins, not how often floods come."

[[check.items]]
label = "The racks' value a year, in dollars"
match = "number"
expected = "9000"
hint = "the ALE the racks save, less what they cost each year."

[[check.items]]
label = "Treatment of the loss above the excess"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?(risk\s+)?(transfer(ring|red|ence|al)?|shar(e|ing))(\s+(of\s+)?(the\s+)?(risk|it))?(\s+(to|with|via|through)\s+(the\s+|an?\s+)?((third[\s-]party\s+)?insurers?|insurance(\s+compan(y|ies))?|(a\s+)?third[\s-]part(y|ies)))?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(risk\s+)?(accept(ance|ing)?|avoid(ance|ing)?|mitigat(e|ion|ing)|reduc(e|tion|ing)|ignor(e|ing)|exceptions?|exemptions?))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|insurance|insurers?|via|through|by|the|third|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|lena)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "insurance doesn't stop the flood or shrink the damage. It changes who pays for the part above the excess."

[[check.items]]
label = "Better value: the racks or the insurance?"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((definitely|clearly|obviously|probably)\s+)?(the\s+|a\s+|an\s+)?(((buy|choose|pick|get|go\s+with|hire)\s+)?(the\s+)?(raised\s+)?racks?(\s+wins?|\s+(are|is)\s+(better(\s+value)?|worth\s+more|the\s+better\s+(buy|value|choice|option)))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)(not\s+(the\s+)?insurance|[$]?9,?000(\s+a\s+year)?\s+(against|vs\.?|versus|to)\s+[−-]\s*[$]?500(\s+a\s+year)?|((because|since|as)\s+)?((the\s+)?insurance\s+(loses(\s+(money|[$]?500(\s+a\s+year)?))?|is\s+negative|is\s+worse|is\s+a\s+loss|is\s+worth\s+(less|[−-]\s*[$]?500(\s+a\s+year)?)|gives\s+[−-]\s*[$]?500(\s+a\s+year)?|would\s+lose\s+money|costs\s+more(\s+than\s+it\s+saves)?)|((they|the\s+racks)\s+(save|are\s+worth|give)\s+[$]?9,?000(\s+a\s+year)?|they[’']?re\s+worth\s+[$]?9,?000(\s+a\s+year)?|they[’']?re\s+(better(\s+value)?|worth\s+more)|(worth\s+)?[$]?9,?000(\s+a\s+year)?)))|\s+(over|rather\s+than|instead\s+of|not)\s+(the\s+)?insurance|\s+(because|since)\s+((the\s+)?insurance\s+(loses(\s+(money|[$]?500(\s+a\s+year)?))?|is\s+negative|is\s+worse|is\s+a\s+loss|is\s+worth\s+(less|[−-]\s*[$]?500(\s+a\s+year)?)|gives\s+[−-]\s*[$]?500(\s+a\s+year)?|would\s+lose\s+money|costs\s+more(\s+than\s+it\s+saves)?)|((they|the\s+racks)\s+(save|are\s+worth|give)\s+[$]?9,?000(\s+a\s+year)?|they[’']?re\s+worth\s+[$]?9,?000(\s+a\s+year)?|they[’']?re\s+(better(\s+value)?|worth\s+more)|(worth\s+)?[$]?9,?000(\s+a\s+year)?))|\s*\(\s*([$]?9,?000(\s+a\s+year)?\s+(against|vs\.?|versus|to)\s+[−-]\s*[$]?500(\s+a\s+year)?|[$]?9,?000(\s+a\s+year)?)\s*\))?'''
hint = "work out the insurance's value as you did the racks'. With insurance, what Larkspur still pays for each flood is the excess."

[[check.items]]
label = "The kind of document Lena follows"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((ben[’']?s\s+|lena[’']?s\s+)?((flood|cold[\s-]?room|emergency|night|numbered|written|response|step[\s-]by[\s-]step)\s+)*(runbook|run[\s-]book|sop|standard\s+operating\s+procedure(\s*\(sop\))?|((operating|standard)\s+)?procedure)s?(\s+(for|on|in|during)\s+(the\s+)?(cold[\s-]?rooms?|floods?|flooding))*)((\s*[,;—–]\s*|\s+-+\s*)not\s+((a\s+|an\s+|the\s+)?(playbooks?|polic(y|ies)|guidelines?|plans?|bcp|drp|(business\s+continuity|disaster\s+recovery|incident\s+response|response)\s+plans?|checklists?))(\P{L}.*)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?standards?(\s*[,;:.—–]\s*.*|\s+-+\s*.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|lena)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "numbered steps for one situation, followed the same way every time. What kind of document is that?"

[[check.items]]
label = "Stretch: the name for the risk left after the racks"
match = "regex"
optional = true
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?residual(\s+risk)?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(inherent|accepted|transferred|total|remaining)(\s+risk)?|(the\s+)?(risk\s+)?(appetite|tolerance))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|about|around|of|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|lena)\b(\P{L}.*)?|[$−-]?\s*\d.*)?|\s+((is|of|about|around|roughly|approximately)\s+)?[$]?\d.*|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "Security basics named what's left once a control is in place."
+++
# Project: the business case

## Concept

This is the chapter's project. There's no new idea in it. Margaret has to decide what to do about flooding at the Brisbane depot's cold room, and Ben has brought her the figures. She wants your business case before she decides.

## Example

One box from a bakery's business case on its cool room:

> The cool room holds $8,000 of stock. A power cut long enough to warm it would spoil about 25% of it.

| Box | Answer |
|---|---|
| SLE of a long power cut | 2000 |

8,000 × 25% = $2,000. Each box after the first builds on the one before, so work through them in order.

## Try it

Ben's figures, as of Tuesday 3 November:

```
BRISBANE COLD ROOM: FLOODING
Stock     about $200,000 of Hollin's
          medicines at any time;
          Larkspur pays for any
          stock lost in its care
Damage    a flood ruins everything
          on the bottom shelves:
          about 40% of the stock
Floods    the river reaches the
          cold room about once in
          4 years
Racks     raised racks would leave
          only 10% of the stock
          low enough to be ruined;
          floods come as often;
          $6,000 a year to hire
Insurance $5,500 a year; pays any
          flood loss above a
          $60,000 excess per flood
```

Margaret will buy the racks or the insurance, not both.

When a flood warning comes at night, Lena, Brisbane's night supervisor, works through a numbered list Ben wrote for the cold room: move the bottom shelves' stock up, switch the compressors to the generator, ring Ben, and log the temperatures every 30 minutes.

Fill in the boxes:

1. the SLE of a cold-room flood;
2. the ALE of cold-room flooding;
3. the ALE with the raised racks;
4. the racks' value a year;
5. the treatment the insurance would be for the loss above the excess;
6. which is better value for Larkspur, the racks or the insurance;
7. the kind of document Lena follows.

Type each amount in dollars, as a whole number (the $ sign is optional).

**Stretch goal:** name the risk that's left once the racks are in. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Work down the figures in order: one flood's cost, then a year's, then the same with the racks, then what the racks are worth. For the insurance, the excess is what Larkspur still pays each time it floods.

## Check

| Box | Accepted, ignoring capitals |
|---|---|
| SLE | 80000, 80,000, $80,000 |
| ALE | 20000, $20,000 a year |
| ALE with racks | 5000, $5,000 |
| Racks' value | 9000, $9,000 a year |
| Treatment | transfer, transferring, risk transfer, transfer the risk to the insurer, transfer via insurance, transfer to a third party, share, risk sharing |
| Better value | the racks, raised racks, buy the racks, the racks win, the racks are better value |
| Document | runbook, SOP, standard operating procedure, procedure, the flood runbook, a flood response procedure, a runbook for the cold room, Ben's cold-room procedure |
| Stretch | residual, residual risk, the residual risk |

Each word box also takes a short lead-in such as "It's" and a reason after it, except the racks box. The treatment, document and stretch boxes also take a contrast naming a wrong option, such as "transfer, not acceptance". That one takes the racks alone, or with a comparison that's true of these figures: "the racks, not the insurance", "racks over insurance", "racks: $9,000 against -$500", "racks; the insurance is worth -500", "the insurance loses money" or "because the insurance costs more than it saves". The stretch takes the amount after it.

SLE: 200,000 × 40% = 80,000. 200,000 (the whole stock) and 40 fail.

ALE: once in 4 years is an ARO of 0.25, so 80,000 × 0.25 = 20,000. 80,000 (one flood) and 320,000 (multiplied by 4 instead) fail.

ALE with racks: 200,000 × 10% × 0.25 = 5,000. 20,000 fails: that's one flood's cost with the racks, not a year's.

Racks' value: 20,000 − 5,000 − 6,000 = 9,000. 15,000 fails (the cost left out), 14,000 (the ALE after left out), 21,000 (the cost added), -9,000 (the whole sum the wrong way round), -21,000 (the ALE before taken from the ALE after), and 54,000 (the SLEs, 80,000 − 20,000 − 6,000, used instead of the ALEs).

Treatment: insurance passes the loss above the excess to the insurer, which is **transferring** that part of the risk; the $60,000 excess is the part Larkspur still accepts. Security basics also called it sharing, so share and sharing pass too. Avoid, accept, mitigate and reduce fail: the insurer's part isn't stopped, kept, or made less likely or less harmful. "Insurance" alone fails: it's how the risk is treated, not which treatment.

Better value: the racks. With insurance Larkspur still pays the $60,000 excess for each flood, an ALE of 60,000 × 0.25 = 15,000, so the insurance's value is 20,000 − 15,000 − 5,500 = -500 a year: it costs more than it saves, against the racks' 9,000. The insurance is the cheaper buy ($5,500 against $6,000 a year), but comparing prices alone ignores what each leaves Larkspur to pay, so "insurance, it's cheaper" fails. Leaving out the excess fails too: 20,000 − 5,500 = 14,500 makes the insurance look better than the racks, but Larkspur still pays the first $60,000 of every flood. Insurance, both and neither fail. Insurance can still be worth it for a loss too big to bear; on these figures, the racks win.

Document: numbered steps for one situation, followed the same way each time, are a procedure: a runbook or an SOP. A playbook fails: it's for a kind of security incident, and a flood is an operations event. Policy, guideline, standard, plan, business continuity plan and checklist fail: a plan says what the organisation will do, and the steps that carry it out are a procedure.

Stretch: the risk left after a control is the **residual risk**. Inherent risk (the risk before any control), accepted risk and "remaining" fail.

It draws on: **Guidelines, standards, procedures and plans**, **Finding and owning risks**, **Qualitative or quantitative**, **SLE, ARO and ALE**, **The exposure factor**, **Impact, appetite and tolerance**, **What a control is worth**, and Security basics' **Four ways to treat a risk**.
