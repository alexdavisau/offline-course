+++
key = "lock-down-the-tracking-app"
work_area = "answer"
project = true
builds_on = ["input-validation", "secure-cookies", "email-authentication", "read-dns-records", "read-the-headers"]

[check]
type = "answers"

[[check.items]]
label = "The cookie another site's form would carry"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((cookie\s+)?map_embed(=zt5)?(\s+cookie)?|the\s+map_embed\s+one|map_embed\s+one)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "a form posted from another site starts a cross-site request. Which SameSite value lets a cookie go with it?"

[[check.items]]
label = "The cookie that can travel over plain HTTP"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((cookie\s+)?lang(=en-au)?(\s+cookie)?|the\s+lang\s+one|lang\s+one)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "which header leaves out the attribute that keeps a cookie to HTTPS?"

[[check.items]]
label = "The DMARC policy to end at"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((p\s*=\s*)?reject(\s+policy)?|(move\s+|moving\s+|go\s+|going\s+|change\s+|changing\s+)?(it\s+)?(on\s+)?to\s+(p\s*=\s*)?reject|rejection)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the record already quarantines. What's the last step on the path from none?"

[[check.items]]
label = "SPF's result for mail from 192.0.2.27"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((spf\s+)?(hard[\s-]?)?fail(s|ed|ure)?|(it\s+)?(gets\s+|is\s+)?(an?\s+)?(spf\s+)?(hard[\s-]?)?fail(ed|ure)?(\s+result)?|(it\s+)?fails(\s+spf)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the record ends in -all. What result does that give a server that isn't listed? (What a receiver then does is another question.)"

[[check.items]]
label = "The check that would have passed DMARC without the footer"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(dkim(\s+(check|signature|signing))?|domain\s?keys\s+identified\s+mail|the\s+dkim\s+one|dkim[,:]?\s+(it\s+)?(aligns|is\s+aligned|was\s+aligned))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "one check passed, but for which domain? Which result names larkspur-freight.example?"

[[check.items]]
label = "The DMARC change BIMI needs"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((set\s+|raise\s+|raising\s+|change\s+|increase\s+|increasing\s+|move\s+|put\s+)?(the\s+)?pct\s*(=|to|at|of)?\s*100(\s*%|\s+percent)?|100\s*(%|percent)(\s+(enforcement|quarantine|of\s+(the\s+)?(mail|messages|failing\s+mail)))?|(quarantine|enforcement|enforce|enforced)\s+(at|on|for)\s+(100\s*(%|percent)|all\s+(the\s+)?(failing\s+)?(mail|messages|email))|full\s+enforcement|(p\s*=\s*)?reject|(move\s+|moving\s+|change\s+|go\s+)?(it\s+)?to\s+(p\s*=\s*)?reject|(p\s*=\s*)?quarantine\s+(with|and)\s+pct\s*=?\s*100|pct\s*=?\s*100\s+or\s+(p\s*=\s*)?reject|(p\s*=\s*)?reject\s+or\s+pct\s*=?\s*100)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the record quarantines, but only some failing mail. BIMI accepts quarantine only when it covers all of it, or reject at any share."

[[check.items]]
label = "Stretch: the control that stops LK-1' OR 1=1"
match = "regex"
optional = true
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((server[\s-]side\s+)?(input\s+)?validation(\s+on\s+the\s+server)?|(server[\s-]side\s+)?(input\s+)?validation\s+(with|using|against)\s+(an?\s+)?(allow[\s-]?list|pattern|regex|regular\s+expression)|(an?\s+)?allow[\s-]?list(ing)?(\s+(validation|pattern|check))?|allow[\s-]?list\s+(input\s+)?validation|validat(e|ing)\s+(the\s+)?(input|reference|ref)(\s+(with|using|against)\s+(an?\s+)?(allow[\s-]?list|pattern|regex))?|(a\s+)?(re\.)?fullmatch(\s+(check|pattern))?|parameteri[sz]ed\s+(queries|query|statements?|sql)|prepared\s+statements?|bound\s+parameters|query\s+parameters)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|which|then|the\s+reference|the\s+input)\b(\P{L}.*)?)?|\s*\((because|since|so|it|its|it[’']s|the|as)\b.*|\s+(because|since|so)\b.*|\s+as\s+(it|its|the|they|this|that|there)\b.*)?'''
hint = "name a control that holds the reference to the shape it must have, or keeps it out of the SQL text altogether."
+++
# Project: lock down the tracking app

## Concept

This is the chapter's project. There's no new idea in it. Before the tracking app's next release, Tom wants one review of its cookies and of Larkspur's mail domain.

## Example

One step of the review, on a vet clinic's booking site:

```
Set-Cookie: pet=Rk2; Path=/;
  HttpOnly; SameSite=Lax
```

| Box | Answer |
|---|---|
| The cookie that can travel over plain HTTP | pet |

`pet` has no `Secure`, so the browser sends it over `http://` too.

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

**2. The mail domain.** Since you last read the records, the reports have come back clean and Sam has moved DMARC on. The records now:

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

**3. A forwarded invoice.** Larkspur emailed an invoice to Hollin Pharma's accounts list. The list sent it on to its members with a footer added, and one member's server put it in junk. Its header (wrapped to fit):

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

Fill in each box: the two cookies by name; the DMARC policy to end at once quarantine has run cleanly; SPF's result for mail from 192.0.2.27; the check that would have passed DMARC if the list hadn't added the footer; and the change BIMI needs in the DMARC record.

**Stretch goal:** the tracking API's parcel lookup has been sent `LK-1' OR 1=1`. In a few words, name a control that stops it. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the cookies, read what each header leaves out. For the mail, say what each check looks at: SPF the envelope sender, DKIM the signing domain, and DMARC whether either one matches the From: domain.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals, each answer allowed a lead-in (it's, the) and a short reason after it:

- the cookie another site's form would carry: map_embed (also the map_embed cookie, map_embed=Zt5), the only `SameSite=None` cookie; lang and track_session (`Lax`) and csrf_t (`Strict`) fail;
- the cookie that can travel over plain HTTP: lang (also the lang cookie, lang=en-AU), the only one without `Secure`; csrf_t (no `HttpOnly`, which is about scripts) and the rest fail;
- the DMARC policy to end at: reject (also p=reject, move to reject); none, quarantine (the current policy) and pct=100 fail;
- SPF's result for mail from 192.0.2.27: fail (also hard fail, hardfail, SPF fail, it fails); softfail, ~all, neutral, pass, -all and reject fail (reject is what a receiver or DMARC's policy may do with the result, not the result);
- the check that would have passed DMARC without the footer: DKIM (also the DKIM signature, DomainKeys Identified Mail), whose `header.d` is larkspur-freight.example and aligns; SPF fails (it passed for the list's domain, which doesn't align) and so do DMARC and both;
- the change BIMI needs in the DMARC record: pct=100 (also pct to 100, 100%, quarantine at 100%, full enforcement) or p=reject (also reject, move to reject), as BIMI accepts quarantine only at 100% and reject at any share; a bare DMARC, a DMARC record, DMARC p=none, enforcement alone, quarantine and pct=25 fail;
- stretch: input validation (also validation, server-side validation, allow list, allow-list validation, validating the reference against a pattern, fullmatch) or parameterised queries (also parameterized queries, prepared statements); escaping, sanitising, a block list, removing quotes, a WAF and a firewall fail (a block list or a filter in front stops only the tricks it knows).

It draws on: Input validation; Secure cookies; Email authentication; Reading SPF and DMARC records; and Reading Authentication-Results.
