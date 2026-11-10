+++
key = "read-the-headers"
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((it\s+|(the\s+)?(message|email|invoice|mail)\s+)?((should|would|will|must)\s+be\s+|is\s+|gets\s+|get\s+)?(rejected|refused|bounced|blocked|dropped|turned\s+away)|((the\s+)?(receiving\s+)?(server|receiver|mail\s+server)\s+|hollin[’']?s\s+server\s+)?(reject|refuse|bounce|block|drop)(s|ing)?(\s+(it|the\s+message|the\s+invoice|the\s+email))?|turn\s+(it\s+)?away|p\s*=\s*reject|(do\s+not|don[’']?t|never)\s+deliver(\s+it)?|not\s+delivered|(it\s+)?(fails|failed)\s+dmarc(\s*,)?\s+(and|so)\s+(it[’']?s\s+|it\s+is\s+|it\s+gets\s+|is\s+|gets\s+)?(rejected|refused|bounced|blocked|dropped))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|only|just|((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))|(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|no|neither|once|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|so|only|just)\b.*|\s+((and|but)\s+)?then\s+(dmarc\s+(may|will|would|could|can|decides|rejects|quarantines)|the\s+(receiver|server|policy)|it[’']?s\s+up\s+to|it\s+is\s+up\s+to|send(s|ing)?\s+(it\s+)?(a\s+|the\s+)?(aggregate\s+)?(report|reports|rua))\b.*|\s+(and|but)\s+(it|its|it[’']s|they|this|that|still|so|also|only|just|i|we|send(s|ing)?|report(s|ed|ing)?|monitor(s|ed|ing)?|log(s|ged)?|let|keep|may|will|would|should|could|is|was|not|no|dmarc\s+(may|will|would|could|can|then|decides|rejects|quarantines)|the\s+(receiver|server|policy|reports?|failure|message|record|list))\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "both checks passed, but for which domain? Compare it with the From: line."
+++
# Reading Authentication-Results

## Concept

A receiving server writes its checks into an `Authentication-Results:` header:

```
Authentication-Results: mx.club.example;
 spf=pass smtp.mailfrom=club.example;
 dkim=fail header.d=club.example;
 dmarc=pass header.from=club.example
```

- `smtp.mailfrom` is the domain SPF checked (the envelope sender); `header.d` is the domain that signed (DKIM); `header.from` is the From: domain, which DMARC protects.
- DMARC passes only when SPF or DKIM passes **for an aligned domain**: the From: domain itself or, under relaxed alignment, one of its subdomains (`mail.club.example` aligns with `club.example`).
- Forwarding usually breaks SPF, because the forwarding server isn't on the sender's list. DKIM survives forwarding unless something changes the message on the way, such as a footer or a tag added to the subject.

## Example

In the header above, DKIM failed, but SPF passed for `club.example`, the From: domain itself. One aligned pass is enough, so **DMARC passed**.

## Try it

An email reaches Larkspur's accounts team with `From: accounts@hollin-pharma.example`, asking for a parcel invoice to be paid to a new account. Rosa trims its header to the first two results (wrapped here to fit):

```
Authentication-Results:
  mx.larkspur-freight.example;
  spf=pass
    smtp.mailfrom=hollin-pay.example;
  dkim=pass
    header.d=hollin-pay.example
```

Hollin Pharma's DMARC policy is `p=reject`. If Larkspur's mail server follows it, what happens to this email? Type it in a few words, then press **Check**. Press **Reset** to clear your answer.

## Hint

hollin-pay.example looks like Hollin's, but is it Hollin's domain, or a subdomain of it?

## Check

The answer must be that the email is rejected (also accepted, ignoring capitals: reject, reject it, rejected, it should be rejected, refused, bounced, blocked, turned away, p=reject, don't deliver it, the server rejects it, it fails DMARC so it's rejected, the message is rejected, and a short reason after it). Both checks passed, but for hollin-pay.example, a different domain from hollin-pharma.example in the From: line, not a subdomain of it: nothing aligns, so DMARC fails and Hollin's policy asks for rejection. The tempting trap is delivering it because both passed; quarantine, spam, pass and deliver fail, and so does "reject or quarantine".
