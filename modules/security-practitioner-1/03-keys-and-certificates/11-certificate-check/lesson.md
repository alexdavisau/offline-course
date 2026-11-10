+++
key = "certificate-check"
work_area = "answer"
project = true
builds_on = ["algorithms-and-key-lengths", "pki-and-trust", "csr", "read-a-certificate", "revocation"]

[check]
type = "answers"

[[check.items]]
label = "The server with the expired certificate"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|site|server|address|domain|subdomain)\s+|the\s+)?(booking(\.larkspur-freight\.example)?([’']s)?(\s+(server|host|site|certificate|cert|one))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*|\s+(isn[’']t|is\s+not)\b.*)?'''
match = "regex"
hint = "compare each Not After date with today's date, 2026-11-03."

[[check.items]]
label = "The server with the self-signed certificate"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|site|server|address|domain|subdomain)\s+|the\s+)?(legacy-ftp(\.larkspur-freight\.example)?([’']s)?(\s+(server|host|site|certificate|cert|one))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*|\s+(isn[’']t|is\s+not)\b.*)?'''
match = "regex"
hint = "look for a certificate whose issuer is the same as its subject."

[[check.items]]
label = "The server its certificate's wildcard doesn't cover"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|site|server|address|domain|subdomain)\s+|the\s+)?(cold\.syd(\.larkspur-freight\.example)?([’']s)?(\s+(server|host|site|certificate|cert|one))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*|\s+(isn[’']t|is\s+not)\b.*)?'''
match = "regex"
hint = "a wildcard stands for one label. Count the labels in front of larkspur-freight.example."

[[check.items]]
label = "The server whose key is too short"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|site|server|address|domain|subdomain)\s+|the\s+)?(track(\.larkspur-freight\.example)?([’']s)?(\s+(server|host|site|certificate|cert|one))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*|\s+(isn[’']t|is\s+not)\b.*)?'''
match = "regex"
hint = "judge each key by its own family's minimum, not by the size of the number."

[[check.items]]
label = "Which protocol asks about one certificate's revocation, right now"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((by|using|with|via|through)\s+(an\s+|the\s+)?)?(ocsp(\s+(check|query|request|lookup|stapling|responder))?|online\s+certificate\s+status\s+protocol(\s+(check|query|request))?)(\s*,?\s+not\s+(a\s+|the\s+)?(crls?|certificate\s+revocation\s+lists?)\b)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "a downloaded list can be days old. What asks about one certificate, now?"

[[check.items]]
label = "What Sam sends the CA for track's new certificate"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((certificate\s+)?signing\s+request|certificate\s+request|\.csr(\s+file)?|(certificate\s+signing\s+request|csr)(\s+file)?(\s+with\s+(the|his|its|a)\s+(new\s+)?public\s+key(\s+and\s+(the\s+)?(host\s+)?names?)?)?|track\.csr)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the private key stays on the server. What carries the public key and the names?"

[[check.items]]
label = "Stretch: certificates in track's chain, leaf to root (a whole number)"
match = "number"
expected = "3"
hint = "count every certificate from the leaf up to the root, both ends included."
optional = true
+++
# Project: check the certificates

## Concept

This is the chapter's project. There's no new idea in it. Before Hollin Pharma's audit, Tom wants every certificate on Larkspur's public servers checked the way a browser would check it.

## Example

One certificate from a community radio station's server, `studio.radio.example`, trimmed. Today is 2026-11-03.

```
Subject:
  CN=studio.radio.example
Issuer:
  CN=Tallowood Issuing CA 2
Validity
  Not Before: 2026-04-01
  Not After : 2026-09-30
Public Key: RSA 2048 bit
Signature: sha256WithRSAEncryption
SANs:
  studio.radio.example
```

| Box | Answer |
|---|---|
| The server with the expired certificate | studio |

Its `Not After` date, 2026-09-30, is before today, so it has expired. The name matches, the issuer is a CA and the key is long enough; one fault is enough for a browser to refuse it.

## Try it

Today is 2026-11-03. Sam has printed the certificate each of four servers presents, trimmed. Each of the four has exactly one problem.

**1. `cold.syd.larkspur-freight.example`**

```
Subject:
  CN=larkspur-freight.example
Issuer:
  CN=Tallowood Issuing CA 2
Validity
  Not Before: 2026-08-01
  Not After : 2027-02-15
Public Key: ECC P-256
Signature: sha256WithRSAEncryption
SANs:
  larkspur-freight.example
  *.larkspur-freight.example
```

**2. `track.larkspur-freight.example`**

```
Subject:
  CN=track.larkspur-freight.example
Issuer:
  CN=Tallowood Issuing CA 2
Validity
  Not Before: 2026-08-20
  Not After : 2027-03-01
Public Key: RSA 1024 bit
Signature: sha256WithRSAEncryption
SANs:
  track.larkspur-freight.example
```

**3. `legacy-ftp.larkspur-freight.example`**

```
Subject:
  CN=legacy-ftp.larkspur-freight.example
Issuer:
  CN=legacy-ftp.larkspur-freight.example
Validity
  Not Before: 2026-06-01
  Not After : 2027-06-01
Public Key: RSA 2048 bit
Signature: sha256WithRSAEncryption
SANs:
  legacy-ftp.larkspur-freight.example
```

**4. `booking.larkspur-freight.example`**

```
Subject:
  CN=booking.larkspur-freight.example
Issuer:
  CN=Tallowood Issuing CA 2
Validity
  Not Before: 2026-04-12
  Not After : 2026-10-28
Public Key: RSA 2048 bit
Signature: sha256WithRSAEncryption
SANs:
  booking.larkspur-freight.example
```

The chain behind track's certificate, leaf first:

```
track.larkspur-freight.example
  Issuer: Tallowood Issuing CA 2
Tallowood Issuing CA 2
  Issuer: Tallowood Root CA
Tallowood Root CA
  Issuer: Tallowood Root CA
```

Fill in the boxes. For a server, the part in front of `larkspur-freight.example` (`track`, `cold.syd`) or its full name will do.

1. the server with the expired certificate;
2. the server with the self-signed certificate;
3. the server its certificate's wildcard doesn't cover;
4. the server whose key is too short;
5. Sam worries cold.syd's key may have leaked: which protocol asks about one certificate's revocation, right now?
6. Sam makes a new RSA 2048 key pair on the track server for its new certificate: what does he send the CA?

**Stretch goal:** how many certificates are in track's chain, from the leaf to the root? Type a whole number. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Take each certificate field by field: compare the dates with today, the issuer with the subject, the key with its family's minimum, and the server's name with the SANs, one label at a time.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason, and a server may be given by the part in front of larkspur-freight.example or by its full name, with 's and server, host, site, certificate or cert after it (lead-ins such as It's, the server or the host allowed):

- expired: booking (Not After 2026-10-28); the other three servers fail;
- self-signed: legacy-ftp (issuer the same as subject); the others fail, and so does the root, which isn't a server;
- wildcard: cold.syd (two labels in front of the domain; the wildcard covers one); cold alone fails;
- key too short: track (RSA 1024); cold.syd fails (ECC P-256 is as strong as RSA 3072);
- revocation now: OCSP (also online certificate status protocol, an OCSP check, query or request, OCSP stapling, by or using OCSP, OCSP, not a CRL; CRL, certificate revocation list and the expiry date fail);
- what goes to the CA: CSR (also a CSR, certificate signing request, signing request, certificate request, the CSR file, the .csr file, track.csr, a CSR with the public key and names; the private key, both keys and the public key alone fail);
- stretch: 3 (number match: 3, three; 2, without the root, and 4 fail).

Each certificate has exactly one planted fault: cold.syd's is its coverage only (valid dates within the 200-day limit that applied when it was issued, a public CA, a strong ECC key); track's is its key only (a public CA must not issue RSA 1024, which is why it's worth flagging; the fault is planted); every public CA certificate still valid was issued after 2026-03-15 and lasts 200 days or fewer, as SC-081 then required, and legacy-ftp's year is allowed because it's self-signed; legacy-ftp's is its self-signature only; booking's is its expiry only.

It draws on: Algorithms and key lengths; Chains of trust; Asking for a certificate; Reading a certificate; and Revoked certificates.
