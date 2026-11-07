+++
key = "read-a-certificate"
work_area = "answer"

[check]
type = "answer"
# The host's name, with or without the domain (dock.syd or
# dock.syd.larkspur-freight.example); lead-ins ("it's", "the host") and a
# reason allowed, as in every name answer in this course. A part of it
# (dock, syd) or a second host after it fails.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|site|server|address|domain|subdomain)\s+|the\s+)?(dock\.syd(\.larkspur-freight\.example)?([’']s)?(\s+(server|host|site|certificate|cert|one))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*|\s+(isn[’']t|is\s+not)\b.*)?'''
match = "regex"
hint = "a wildcard stands for one label, the part between two dots. Count the labels in front of larkspur-freight.example in each host."
+++
# Reading a certificate

## Concept

An `openssl x509 -text` printout has a handful of fields that matter:

- **Subject**: who it was issued to. `CN` is the common name.
- **SANs** (subject alternative names): every name it covers. Browsers match the address against these, not the CN.
- **Issuer**: the CA that signed it. An issuer the same as the subject means self-signed.
- **Validity**: `Not Before` and `Not After`. Outside those dates it's invalid. Public CAs' maximum shrinks in steps (CA/Browser Forum ballot SC-081): 398 days, then 200 from 2026-03-15, 100 from 2027-03-15 and 47 from 2029-03-15. Internal and self-signed ones set their own.
- **Public Key**: the algorithm and size, judged as in **Algorithms and key lengths**.
- **Signature**: how the CA signed it: SHA-256, not MD5 or SHA-1.

To check a host, find a SAN that matches it exactly, or a wildcard SAN whose `*` stands for exactly one label of it.

## Example

A vet clinic's certificate, trimmed:

```
Subject: CN=*.vetclinic.example
Issuer:  CN=Tallowood Issuing CA 2
Validity
  Not Before: 2026-07-01
  Not After : 2027-01-15
Public Key: RSA 2048 bit
Signature: sha256WithRSAEncryption
SANs:
  *.vetclinic.example
```

It covers `book.vetclinic.example` and `pets.vetclinic.example`. It doesn't cover **vetclinic.example** itself: there's no label for the `*` to stand for, and no SAN names the bare domain.

## Try it

Sam has printed the certificate on Larkspur's main web servers, trimmed:

```
Subject: CN=larkspur-freight.example
Issuer:  CN=Tallowood Issuing CA 2
Validity
  Not Before: 2026-08-01
  Not After : 2027-02-01
Public Key: RSA 2048 bit
Signature: sha256WithRSAEncryption
SANs:
  larkspur-freight.example
  *.larkspur-freight.example
```

The same certificate is about to go on four hosts:

- `track.larkspur-freight.example`
- `api.larkspur-freight.example`
- `dock.syd.larkspur-freight.example`
- `larkspur-freight.example`

Which host doesn't it cover? Type the host's name, then press **Check**. Press **Reset** to clear your answer.

## Hint

The bare domain has a SAN of its own. For the others, the `*` may stand for one label only.

## Check

The answer must be dock.syd.larkspur-freight.example (also accepted, ignoring capitals: dock.syd without the domain, the host dock.syd, lead-ins such as It's dock.syd, and the name followed by a reason, such as dock.syd, because the wildcard covers one label). track, api and larkspur-freight.example fail: the wildcard covers the first two, and the bare domain has its own SAN. dock or syd alone fails, and so does a second host after it.
