+++
key = "lock-down-the-tracking-app"
work_area = "answer"
project = true
builds_on = ["input-validation", "secure-cookies", "email-authentication", "read-dns-records", "read-the-headers"]

[check]
type = "answers"

[[check.items]]
label = "The cookie another site's form post would carry"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((only\s+|just\s+)?((cookie\s+)?map_embed(=zt5)?(\s+cookie)?|the\s+map_embed\s+one|map_embed\s+one))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "a form posted from another site starts a cross-site request. Which SameSite value lets a cookie go with it?"

[[check.items]]
label = "The cookie that can travel over plain HTTP"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((only\s+|just\s+)?((cookie\s+)?lang(=en-au)?(\s+cookie)?|the\s+lang\s+one|lang\s+one))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "which header leaves out the attribute that keeps a cookie to HTTPS?"

[[check.items]]
label = "The DMARC policy to end at"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((p\s*=\s*)?reject(\s+policy)?|(move\s+|moving\s+|go\s+|going\s+|change\s+|changing\s+)?(it\s+)?(on\s+)?to\s+(p\s*=\s*)?reject|rejection)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "Sam's record already quarantines. What's the last step on the path from none?"

[[check.items]]
label = "SPF's result for mail from 192.0.2.27"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(spf\s*=\s*(hard[\s-]?)?fail|(spf\s+)?(hard[\s-]?)?fail(s|ed|ure)?|(it\s+)?(gets\s+|is\s+)?(an?\s+)?(spf\s+)?(hard[\s-]?)?fail(ed|ure)?(\s+result)?|(it\s+)?fails(\s+spf)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the record ends in -all. What result does that give a server that isn't listed? (What a receiver then does is another question.)"

[[check.items]]
label = "The check that would have passed DMARC without the footer"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(dkim(\s+(check|signature|signing))?(\s+would\s+have(\s+passed(\s+dmarc)?)?)?|dkim\s*=\s*pass|domain\s?keys\s+identified\s+mail|the\s+dkim\s+one|dkim[,:]?\s+(it\s+)?(aligns|is\s+aligned|was\s+aligned))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "one check passed, but for which domain? Which result names larkspur-freight.example?"

[[check.items]]
label = "The DMARC change BIMI needs"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((set\s+|raise\s+|raising\s+|change\s+|increase\s+|increasing\s+|move\s+|put\s+)?(the\s+)?pct\s*(=|to|at|of)?\s*100(\s*%|\s+percent)?|100\s*(%|percent)(\s+(enforcement|quarantine|of\s+(the\s+)?(mail|messages|failing\s+mail)))?|(quarantine|enforcement|enforce|enforced)\s+(at|on|for)\s+(100\s*(%|percent)|all\s+(the\s+)?(failing\s+)?(mail|messages|email))|full\s+enforcement|(p\s*=\s*)?reject|(move\s+|moving\s+|change\s+|go\s+)?(it\s+)?to\s+(p\s*=\s*)?reject|(set\s+)?(p\s*=\s*)?quarantine\s*[;,]?\s*((with|and)\s+)?pct\s*=?\s*100|pct\s*=\s*100\s*[;,]?\s*((with|and)\s+)?p\s*=\s*quarantine|(the\s+)?pct\s+(should|must)\s+be\s+(set\s+to\s+)?100(\s*%|\s+percent)?|(set|raise|raising|change|changing|increase|increasing|move|moving)\s+(the\s+)?pct\s+from\s+25\s+to\s+100|(remove|removing|drop|dropping|delete|deleting)\s+(the\s+)?pct(\s*=\s*25)?(\s+tag)?|quarantine\s+all\s+(the\s+)?(failing\s+)?(mail|messages|email)|pct\s*=?\s*100\s+or\s+(p\s*=\s*)?reject|(p\s*=\s*)?reject\s+or\s+pct\s*=?\s*100)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "what share of failing mail does Sam's record quarantine?"

[[check.items]]
label = "Stretch: the control that stops LK-1' OR 1=1"
match = "regex"
optional = true
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((use\s+|using\s+)?(an?\s+)?((server[\s-]side\s+)?(input\s+)?validation(\s+on\s+the\s+server)?|(server[\s-]side\s+)?(input\s+)?validation\s+(with|using|against)\s+(an?\s+)?(allow[\s-]?list|pattern|regex|regular\s+expression|(re\.)?fullmatch)|(an?\s+)?allow[\s-]?list(ing)?(\s+(validation|pattern|check))?(\s+on\s+the\s+server)?|allow[\s-]?list\s+(input\s+)?validation(\s+on\s+the\s+server)?|validat(e|ing)\s+(it|the\s+input|the\s+reference|the\s+ref|input|reference)(\s+(on\s+the\s+server|with\s+(an?\s+)?(allow[\s-]?list|pattern|regex|(re\.)?fullmatch)|against\s+(an?\s+|the\s+|its\s+)?(allow[\s-]?list|pattern|regex|format|shape|lk-\S*(\s+and\s+(six|6)\s+digits)?)))?|validat(e|ing)\s+on\s+the\s+server|(a\s+)?(re\.)?fullmatch(\s+(check|pattern))?|parameteri[sz]ed\s+(queries|query|statements?|sql)|prepared\s+statements?|bound\s+parameters|bind\s+variables|query\s+parameters)(\s+(and|or|plus|with|then)\s+(use\s+|using\s+)?(an?\s+)?((server[\s-]side\s+)?(input\s+)?validation(\s+on\s+the\s+server)?|(server[\s-]side\s+)?(input\s+)?validation\s+(with|using|against)\s+(an?\s+)?(allow[\s-]?list|pattern|regex|regular\s+expression|(re\.)?fullmatch)|(an?\s+)?allow[\s-]?list(ing)?(\s+(validation|pattern|check))?(\s+on\s+the\s+server)?|allow[\s-]?list\s+(input\s+)?validation(\s+on\s+the\s+server)?|validat(e|ing)\s+(it|the\s+input|the\s+reference|the\s+ref|input|reference)(\s+(on\s+the\s+server|with\s+(an?\s+)?(allow[\s-]?list|pattern|regex|(re\.)?fullmatch)|against\s+(an?\s+|the\s+|its\s+)?(allow[\s-]?list|pattern|regex|format|shape|lk-\S*(\s+and\s+(six|6)\s+digits)?)))?|validat(e|ing)\s+on\s+the\s+server|(a\s+)?(re\.)?fullmatch(\s+(check|pattern))?|parameteri[sz]ed\s+(queries|query|statements?|sql)|prepared\s+statements?|bound\s+parameters|bind\s+variables|query\s+parameters))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|which|then|the\s+reference|the\s+input)\b(\P{L}.*)?)?|\s*\((because|since|so|it|its|it[’']s|the|as)\b.*|\s+(because|since|so)\b.*|\s+as\s+(it|its|the|they|this|that|there)\b.*)?'''
hint = "name a control that holds the reference to the shape it must have, or keeps it out of the SQL text altogether."
+++
# Project: lock down the tracking app

## Concept

This is the chapter's project. There's no new idea in it. Before the tracking app's next release, Tom wants one review of its cookies and of Larkspur's mail domain.

## Example

One step of the review, on a vet clinic's mail domain:

```
vetclinic.example TXT
  "v=spf1 ip4:198.51.100.236 ~all"
```

| Box | Answer |
|---|---|
| SPF's result for mail from 198.51.100.244 | softfail |

198.51.100.244 isn't listed, and the record ends `~all`, not `-all`, so SPF gives **softfail**. What a receiver then does is up to it and the clinic's DMARC policy.

## Try it

**1. The release's cookies** (headers wrapped here to fit):

```
Set-Cookie: __Host-track_session=
  Hd82kQ0x; Path=/; Secure;
  HttpOnly; SameSite=Lax
Set-Cookie: lang=en-AU; Path=/;
  HttpOnly; SameSite=Lax;
  Max-Age=31536000
Set-Cookie: map_embed=Zt5; Path=/;
  Secure; HttpOnly; SameSite=None
Set-Cookie: csrf_t=r71Pq; Path=/;
  Secure; SameSite=Strict
```

**2. The mail domain.** Sam has drafted the records he'll publish once the reports from today's records come back clean:

```
larkspur-freight.example TXT
  "v=spf1 ip4:192.0.2.25 "
  "ip4:192.0.2.26 "
  "include:_spf.mailhost.example -all"
_dmarc.larkspur-freight.example TXT
  "v=DMARC1; p=quarantine; pct=25; "
  "rua=mailto:dmarc@larkspur-freight"
  ".example"
```

192.0.2.27 is the old mail relay, switched off for mail last month, but a forgotten report job on it still sends. It isn't on the mail host's list.

**3. A forwarded invoice.** Larkspur emailed an invoice to Hollin Pharma's accounts list. The list sent it on to its members with a footer added, and one member's server flagged it. Its header (wrapped to fit):

```
Authentication-Results:
  mx2.hollin-pharma.example;
  spf=pass smtp.mailfrom=
    lists.hollin-pharma.example;
  dkim=fail (body hash did not
    verify) header.d=
    larkspur-freight.example;
  dmarc=fail header.from=
    larkspur-freight.example
```

**4. Marketing** wants Larkspur's logo beside its emails, with BIMI.

Fill in each box: the two cookies by name; the DMARC policy to end at once quarantine has run cleanly; SPF's result for mail from 192.0.2.27 under Sam's record; the check that would have passed DMARC if the list hadn't added the footer; and the change BIMI needs in Sam's DMARC record.

**Stretch goal:** the tracking API's parcel lookup has been sent `LK-1' OR 1=1`. In a few words, name a control that stops it. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the cookies, read what each header leaves out. For the mail, say what each check looks at: SPF the envelope sender, DKIM the signing domain, and DMARC whether either one matches the From: domain.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals, each answer allowed a lead-in (it's, the) and a short reason after it:

- the cookie another site's form post would carry: map_embed (also the map_embed cookie, map_embed=Zt5, only map_embed), the only `SameSite=None` cookie; lang and track_session (`Lax`) and csrf_t (`Strict`) fail;
- the cookie that can travel over plain HTTP: lang (also the lang cookie, lang=en-AU, lang only), the only one without `Secure`; csrf_t (no `HttpOnly`, which is about scripts) and the rest fail;
- the DMARC policy to end at: reject (also p=reject, move to reject); none, quarantine (the draft's policy) and pct=100 fail;
- SPF's result for mail from 192.0.2.27: fail (also hard fail, hardfail, SPF fail, spf=fail, it fails); softfail, ~all, neutral, pass, -all and reject fail (reject is what a receiver or DMARC's policy may do with the result, not the result);
- the check that would have passed DMARC without the footer: DKIM (also the DKIM signature, DomainKeys Identified Mail, DKIM would have, dkim=pass), whose `header.d` is larkspur-freight.example and aligns; SPF fails (it passed for the list's domain, which doesn't align) and so do DMARC and both;
- the change BIMI needs in the DMARC record: pct=100 (also pct to 100, 100%, quarantine at 100%, p=quarantine; pct=100, set p=quarantine; pct=100, pct=100, p=quarantine, pct should be 100, raise pct from 25 to 100, remove the pct tag, since pct defaults to 100, quarantine all failing mail, full enforcement) or p=reject (also reject, move to reject), as BIMI accepts quarantine only at 100% and reject at any share; a bare DMARC, a DMARC record, DMARC p=none, enforcement alone, quarantine and pct=25 fail. Most mailbox providers also want a certificate for the logo, which this course leaves aside;
- stretch: input validation (also validation, server-side validation, allow list, allow-list validation on the server, validate on the server, validating the reference against a pattern, validation with fullmatch) or parameterised queries (also parameterized queries, prepared statements, bind variables, use a parameterised query), or both joined with and; escaping, sanitising, a block list, removing quotes, a WAF and a firewall fail (a block list or a filter in front stops only the tricks it knows).

It draws on: Input validation; Secure cookies; Email authentication; Reading SPF and DMARC records; and Reading Authentication-Results.
