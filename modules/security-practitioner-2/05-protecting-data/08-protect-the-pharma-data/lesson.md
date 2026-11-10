+++
key = "protect-the-pharma-data"
work_area = "answer"
project = true
builds_on = ["data-types-and-states", "tokenisation-and-deidentification", "mask-with-sed", "data-roles", "data-life-cycle-and-compliance"]

[check]
type = "answers"

[[check.items]]
label = "The state of the records while the charts are drawn"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((data\s+)?in[\s-]*use(\s+(data|state))?|(the\s+)?in[\s-]+use\s+state|use)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the records are decrypted on the report server. Are they stored, crossing a network, or being worked on?"

[[check.items]]
label = "The method behind Billing's stand-ins"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((random\s+|vaulted\s+)?(data\s+)?(tokeni[sz](ation|ing|ed)|tokens?(\s+vault)?)(\s+(stand[\s-]*ins?|data|values?))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the stand-ins are random, and only the payment provider can swap them back. Which method keeps a vault?"

[[check.items]]
label = "The hosting firm's role for the reminder data"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?(data\s+)?sub[\s-]*processor(\s+(for|to|of|under)\s+(the\s+|larkspur[’']s\s+)?(text[\s-]*message\s+|texting\s+|sms\s+)?(service|provider|processor|company)\b[^,;:.]*)?|(the\s+)?(text[\s-]*message\s+|texting\s+|sms\s+)?(service|provider)[’']s\s+(data\s+)?sub[\s-]*processor)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|hired|brought|chosen|picked|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Larkspur picked the text-message service, not the hosting firm. Who brought the hosting firm in, and whose instructions does it follow?"

[[check.items]]
label = "Larkspur's role for the reminder data"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?(data\s+)?controller(\s+(for|of)\s+(the\s+)?(drivers[’']?\s+)?(shift\s+)?(reminders?|reminder\s+data|phone\s+numbers|numbers|data))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the role here is an organisation's, under privacy law. Who decides what is kept and why?"

[[check.items]]
label = "0491 572 549 as the call centre sees it"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?([`'\"]?\*{7}\s*549[`'\"]?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "seven stars, then the number's last three digits, with its spaces dropped."

[[check.items]]
label = "The compliance category the medicine column adds"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?((patient[’']?s?|patients[’']|sensitive)\s+)?(health|medical)(\s+(data|information|info|records?|category))?|(protected\s+)?health\s+information|phi|health[\s-]+related(\s+(data|information))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "names, addresses and phones were already personal information. What does knowing someone's medicine reveal?"

[[check.items]]
label = "Stretch: the stage the test copy should have reached by October"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((data\s+)?(secure\s+)?(disposal|destruction|deletion|disposing|destroying|deleting|sanitisation|sanitization|erasure)(\s+(stage|phase))?|(be(ing)?\s+)?(disposed(\s+of)?|destroyed|deleted|sanitised|sanitized|erased)|(destroy|delete|erase|dispose(\s+of)?)(\s+(it|them|the\s+copy))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the study ended in July, and the schedule allows 90 days. What happens to data when its time is up?"
optional = true
+++
# Project: protect the pharma data

## Concept

This is the chapter's project. There's no new idea in it. Rosa has drafted the plan for how Larkspur handles data under the Hollin contract, and Hollin's auditor wants every line named in the auditor's own terms. Tom wants your answers first.

## Example

One line from a sports club's data plan, and one box of its review:

> Doors: the card reader sends each member number to the gym door's lock over the club's Wi-Fi.

| Box | Answer |
|---|---|
| The member number's state on the Wi-Fi | in transit |

It's crossing a network, so it's in transit there. Read each line of the plan for what the data is doing, who decides and who handles it, and what rules reach it.

## Try it

Rosa's draft, as of 3 November:

```
HOLLIN DATA PLAN (draft 1)
Reports   each night the report
          server decrypts the day's
          delivery records into its
          memory and draws Hollin's
          temperature charts
Billing   the bank account numbers
          Hollin's invoices are
          paid from are kept as
          random stand-ins; refunds
          go through the payment
          provider, which swaps
          them back
Reminders Larkspur decides which
          shift reminders go to
          which drivers' phones,
          and when; a text-message
          service sends them, from
          servers run by a hosting
          firm the service picked
Support   the call centre gets the
          nightly masked customer
          list
Records   each delivery record
          holds the patient's name,
          address, phone and the
          medicine delivered
Test copy Ana's copy of last year's
          records, made for a
          depot-planning study
          that ended in July; the
          retention schedule
          allows 90 days
```

Fill in the boxes:

1. the state of the delivery records while the report server draws the charts;
2. the method behind Billing's stand-ins;
3. the hosting firm's role for the reminder data;
4. Larkspur's role for the reminder data;
5. the number `0491 572 549` as the call centre sees it;
6. the compliance category the medicine column adds to the records.

**Stretch goal:** by October, Ana's test copy should have reached a later stage of its life cycle. Which? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the roles, follow the chain: who picked whom, and who decides why the data is used. For the category, ask what a delivery record says about a patient that a customer list doesn't.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may have a lead-in (it's, the, a) and a short reason after it (after punctuation, or after a word such as because, since or not):

- the state: in use (also data in use, in-use, the in-use state, use, and "in use (in memory)"): the records are decrypted in the report server's memory while it works on them. At rest and in transit fail, and so do "in memory", "being processed" and "in RAM": they say where the records are, and the box asks for the state's name;
- the method: tokenisation (also tokenization, tokenising, tokenised, tokens, random tokens, tokenised stand-ins, a token vault, tokenisation with a vault): the stand-ins are random and only the payment provider's vault maps them back. Masking (no way back), hashing (the same number always gives the same hash), encryption (anyone with the key undoes it), pseudonymisation (the privacy-law word for any stand-in, not the method), obfuscation, de-identification and data transpose fail;
- the hosting firm: a subprocessor (also sub-processor, sub processor, data subprocessor, the text-message service's subprocessor, a subprocessor for or of the service, a subprocessor hired by the service): the text-message service is Larkspur's processor, and it brought the hosting firm in. Processor (the hosting firm doesn't act on Larkspur's instructions), custodian, controller, owner, host, third party and subcontractor fail;
- Larkspur: the controller (also data controller, controller for or of the reminder data): it decides which drivers get which reminders, and when. Owner fails: a data owner is a person inside an organisation, accountable for a set of data, and the box asks for Larkspur's role as an organisation under privacy law. Processor, joint controller, custodian and steward fail;
- the masked number: `*******549`, with or without a space before 549 and with quotes or backticks round it. Eight or six stars, other last digits, the number unmasked and the stars with the spaces kept (`**** *** 549`) fail;
- the category: health (also health data, information or records, the patient's health data, sensitive health information, medical, medical data, information or records, PHI, protected health information, health-related): a medicine tied to a named patient says something about their health. Personal information fails, since the names, addresses and phones already made the records personal, and so do PII, legal, financial, sensitive, "special category" and "health and personal";
- stretch: disposal (also data disposal, destruction, deletion, erasure, sanitisation, secure disposal, destroyed, deleted, disposed of, destroy it, dispose of it): the study ended in July, so its 90 days ran out in October. Retention (the stage it overstayed), archiving, distribution and "retention and disposal" fail.

It draws on: Data types and states; Tokenisation and de-identification; Mask with sed; Data roles; and Data life cycle and compliance.
