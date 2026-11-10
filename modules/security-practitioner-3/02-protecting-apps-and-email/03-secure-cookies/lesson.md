+++
key = "secure-cookies"
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((only\s+|just\s+)?((cookie\s+)?prefs(=units-km)?(\s+cookie)?|the\s+prefs(=units-km)?\s+one|prefs\s+one))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "a script running in the page reads cookies the way the page's own code does. Which header lets that happen?"
+++
# Secure cookies

## Concept

A server sets a cookie with a `Set-Cookie` header. Its attributes decide where the browser sends it, and who can read it:

| Attribute | Effect |
|---|---|
| `Secure` | sent only over HTTPS |
| `HttpOnly` | page scripts can't read it |
| `SameSite=Strict` | never sent with a request that starts on another site |
| `SameSite=Lax` | sent when someone follows a link here from another site, not with its form posts or hidden requests |
| `SameSite=None` | always sent; browsers refuse it without `Secure` |
| `Max-Age`, `Expires` | kept until then; with neither, it's a **session cookie**, gone when the browser closes |

A name starting `__Host-` makes the browser refuse the cookie unless it has `Secure` and `Path=/` and no `Domain`, so a neighbouring subdomain can't overwrite it.

A secure cookie for a sign-in has `Secure`, `HttpOnly` and `SameSite`.

## Example

A library's catalogue sets (headers are wrapped here to fit):

```
Set-Cookie: loan=Qd71; Path=/;
  HttpOnly; SameSite=Strict
```

There's no `Secure`, so on a page loaded over plain `http://` the browser **sends `loan` in clear text**, where anyone on the same public Wi-Fi can copy it. `Strict` means a link from the council's website arrives without it, so the reader signs in again.

## Try it

A customer reports odd text in a parcel's delivery note on the tracking page. Ana fears it's a script that runs in the browser of everyone who views the parcel. The tracking site sets these three cookies:

```
Set-Cookie: sid=Jq4w0Lm2; Path=/;
  Secure; HttpOnly; SameSite=Lax
Set-Cookie: prefs=units-km; Path=/;
  Secure; SameSite=Lax;
  Max-Age=31536000
Set-Cookie: cart=7710; Path=/;
  HttpOnly; SameSite=Strict
```

If the script is real, which cookie can it read? Type the cookie's name, then press **Check**. Press **Reset** to clear your answer.

## Hint

Look for what each header leaves out, and ask which missing attribute matters to a script already inside the page.

## Check

The answer must be prefs (also accepted, ignoring capitals: the prefs cookie, prefs=units-km, only prefs, prefs only, It's prefs, and a short reason after it). sid and cart have `HttpOnly`, so a page script can't read them. cart is the tempting trap: it has no `Secure`, which lets it travel over plain HTTP, but that doesn't let a script read it. Two names, none, and all of them fail.
