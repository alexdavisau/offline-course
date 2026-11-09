+++
key = "read-dns-records"
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((none|p\s*=\s*none|nothing(\s+(at\s+all|special|different|extra))?|no\s+(action|change|special\s+treatment)(\s+is\s+taken)?|(take|takes|taking)\s+no\s+action|do\s+nothing)(\s*[,:;—–-]+\s*(it[’']?s\s+|it\s+is\s+|they[’']?re\s+|(it|they)\s+(is|are|gets?)\s+|just\s+|only\s+)?((all|simply|also|just|still)\s+)*((deliver(ed|s)?|accept(ed|s)?)(\s+(it|them|the\s+(reminders?|messages?|emails?|invoices?)))?(\s+(as\s+(usual|normal|normally)|normally|anyway|like\s+any\s+other))?|(report(ed|s|ing)?|monitor(ed|s|ing)?)(\s+(it|them|only))?)(\s+(and|but)\s+(it[’']?s\s+|it\s+is\s+|they[’']?re\s+|(it|they)\s+(is|are|gets?)\s+|just\s+|only\s+)?((all|simply|also|just|still)\s+)*((deliver(ed|s)?|accept(ed|s)?)(\s+(it|them|the\s+(reminders?|messages?|emails?|invoices?)))?(\s+(as\s+(usual|normal|normally)|normally|anyway|like\s+any\s+other))?|(report(ed|s|ing)?|monitor(ed|s|ing)?)(\s+(it|them|only))?))?)?|(it[’']?s\s+|it\s+is\s+|they[’']?re\s+|(it|they)\s+(is|are|gets?)\s+|just\s+|only\s+)?((all|simply|also|just|still)\s+)*((deliver(ed|s)?|accept(ed|s)?)(\s+(it|them|the\s+(reminders?|messages?|emails?|invoices?)))?(\s+(as\s+(usual|normal|normally)|normally|anyway|like\s+any\s+other))?|(report(ed|s|ing)?|monitor(ed|s|ing)?)(\s+(it|them|only))?)(\s+(and|but)\s+(it[’']?s\s+|it\s+is\s+|they[’']?re\s+|(it|they)\s+(is|are|gets?)\s+|just\s+|only\s+)?((all|simply|also|just|still)\s+)*((deliver(ed|s)?|accept(ed|s)?)(\s+(it|them|the\s+(reminders?|messages?|emails?|invoices?)))?(\s+(as\s+(usual|normal|normally)|normally|anyway|like\s+any\s+other))?|(report(ed|s|ing)?|monitor(ed|s|ing)?)(\s+(it|them|only))?))?|report(s|ing)?\s+only|let\s+(it|them)\s+through|treat\s+(it|them)\s+as\s+normal(\s+mail)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so\s+((it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*|it[’']s|they[’']re|the\s+receiver)\s+(still\s+|just\s+|only\s+|simply\s+|all\s+|also\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|only|just|((and|but)\s+)?then\s+(send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua)|report(s|ed|ing)?|it[’']?s\s+up\s+to|it\s+is\s+up\s+to)|(and|but)\s+((it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|it[’']s\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|they[’']re\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(is|was)\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|its\s+(policy|record)|this|that|still|so\s+((it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*|it[’']s|they[’']re|the\s+receiver)\s+(still\s+|just\s+|only\s+|simply\s+|all\s+|also\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|also|only|just|i|we|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua)|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|not|no|dmarc\s+(may\s+report|will\s+report|would\s+report|reports|only\s+reports|then\s+reports|decides\s+nothing)|the\s+(receiver|server|message|email|mail)\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|the\s+(policy|reports?|record|list|failure))|(it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|it[’']s\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|they[’']re\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(is|was)\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|its\s+(policy|record)|it[’']?s\s+(only\s+|just\s+)?(p|none|monitoring)|it\s+is\s+(only\s+|just\s+)?(p|none|monitoring)|this|that|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|p|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so\s+((it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*|it[’']s|they[’']re|the\s+receiver)\s+(still\s+|just\s+|only\s+|simply\s+|all\s+|also\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|only|just)\b.*|\s+((and|but)\s+)?then\s+(send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua)|report(s|ed|ing)?|it[’']?s\s+up\s+to|it\s+is\s+up\s+to)\b.*|\s+(and|but)\s+((it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|it[’']s\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|they[’']re\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(is|was)\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|its\s+(policy|record)|this|that|still|so\s+((it|they)(\s+(is|are|was|gets?|still|all|simply|also|just))*|it[’']s|they[’']re|the\s+receiver)\s+(still\s+|just\s+|only\s+|simply\s+|all\s+|also\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|also|only|just|i|we|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua)|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|not|no|dmarc\s+(may\s+report|will\s+report|would\s+report|reports|only\s+reports|then\s+reports|decides\s+nothing)|the\s+(receiver|server|message|email|mail)\s+(still\s+|just\s+|only\s+)?(gets?\s+|is\s+|are\s+)?(deliver(ed|s)?|accept(ed|s)?|report(ed|s)?|monitor(ed|s)?|log(ged|s)?|let\s+through|arrives?|goes\s+through|gets\s+through|lands?\s+in\s+the\s+inbox|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|the\s+(policy|reports?|record|list|failure))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the reminders fail DMARC. Which policy is published, and what does that policy ask a receiver to do with failing mail?"
+++
# Reading SPF and DMARC records

## Concept

Both are DNS **TXT** records; a long one shows as quoted strings joined end to end.

```
"v=spf1 ip4:198.51.100.232 "
"include:_spf.mailco.example ~all"
```

`ip4:` names an address that may send, `include:` adds another domain's list, and the last term covers everyone else: `-all` gives **fail**, `~all` **softfail** (suspect, not failed), `?all` **neutral**. SPF only reports; the receiver, or DMARC's policy, decides what happens.

DMARC sits at `_dmarc.` plus the domain:

```
"v=DMARC1; p=reject; pct=50; "
"rua=mailto:dm@club.example"
```

`p` is the policy for failing mail. `pct` is the share it applies to (default 100); the rest gets one step milder. BIMI accepts quarantine only at pct=100, and reject at any share. Domains usually step from none to quarantine to reject as reports come back clean. `rua` receives daily **aggregate** reports, `ruf` single-failure (**forensic**) reports. `adkim` and `aspf` choose **relaxed** alignment (the default: a subdomain counts) or **strict** (an exact match).

## Example

A local council publishes:

```
council.example TXT
  "v=spf1 ip4:198.51.100.233 -all"
_dmarc.council.example TXT
  "v=DMARC1; p=reject"
```

A message with the council's address in its From: line and bounce address, sent from 198.51.100.234, gets SPF **fail**: that server isn't listed. Without a DKIM signature it fails DMARC, so the policy asks receivers to **reject** it. The rejection comes from DMARC's policy; SPF only said fail.

## Try it

Larkspur Freight's records today:

```
larkspur-freight.example TXT
  "v=spf1 ip4:192.0.2.25 "
  "include:_spf.mailhost.example ~all"
_dmarc.larkspur-freight.example TXT
  "v=DMARC1; p=none; "
  "rua=mailto:dmarc@larkspur-freight"
  ".example"
```

Larkspur's depot reminder service sends delivery reminders from 198.51.100.235 with Larkspur's address as both the From: line and the bounce address. That server isn't in Larkspur's record or the mail host's list, and the service doesn't sign with DKIM yet.

When a customer's mail server checks one of those reminders, what does Larkspur's DMARC record ask it to do with the message? Type it in a few words, then press **Check**. Press **Reset** to clear your answer.

## Hint

Work along the chain: what SPF gives, whether DMARC passes, and then what this policy asks for.

## Check

The answer must be that the record asks for nothing to be done: the message is delivered as usual and only reported (also accepted, ignoring capitals: none, p=none, nothing, no action, no action is taken, do nothing, deliver it, delivered as normal, just report, monitor only, let it through, accept it, It's nothing, deliver it but report the failure, nothing, they all get delivered, nothing, it is simply reported, deliver it and the receiver sends a report, deliver it and then report it, nothing, so the receiver reports it, nothing, it's simply delivered, and a short reason after it). SPF gives softfail (`~all`), there's no DKIM, so DMARC fails; but `p=none` asks for no action, only the aggregate reports. Quarantine, spam, junk and reject fail (the tempting trap: the message did fail, but this policy doesn't act on failures); so do softfail and fail, which are SPF results, not what DMARC asks for, "deliver it to spam" and "nothing, so it is rejected".
