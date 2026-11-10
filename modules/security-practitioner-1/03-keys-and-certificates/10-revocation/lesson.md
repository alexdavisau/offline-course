+++
key = "revocation"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Hollin Pharma's integration server connects to Larkspur's API. The API's private key leaked yesterday, and Larkspur's CA revoked its certificate at 8 am today. Hollin's server last downloaded the CA's revocation list on Sunday.

Which check would catch the revoked certificate straight away?"""
hint = "which of these asks about the certificate as it is now, rather than as it was?"

[[check.items.options]]
text = "an OCSP query to the CA's responder, sent now"
correct = true
why = "OCSP asks the CA's responder about this one certificate at this moment, and the answer is \"revoked\"."

[[check.items.options]]
text = "the CRL Hollin's server downloaded on Sunday"
why = "A CRL is a snapshot. Sunday's list was made before this morning's revocation, so the certificate isn't on it until the next download."

[[check.items.options]]
text = "the certificate's expiry date, 2027-05-01"

[[check.items.options]]
text = "checking that the certificate's chain still leads to a trusted root"
why = "Revoking changes no signature: the chain checks out exactly as before. Only a revocation check can tell."
+++
# Revoked certificates

## Concept

Sometimes a certificate must be cancelled before it expires: its private key leaked, say. The CA **revokes** it, and clients must find out:

- **CRL** (certificate revocation list): a signed list of revoked certificates' serial numbers, published by the CA on a schedule. Clients keep it until the next one, so a fresh revocation can go unseen for days.
- **OCSP** (Online Certificate Status Protocol): the client asks the CA's responder about one certificate, now, and gets back "good", "revoked" or "unknown".
- **OCSP stapling**: the server fetches a recent signed OCSP answer itself and attaches it to the TLS handshake, so clients needn't ask the CA (quicker, and more private).

Browsers today mostly rely on revocation lists pushed to them instead, with short certificate lifetimes doing more of the work (Let's Encrypt ended its OCSP service in 2025). The exam still asks about all three.

## Example

A school's mail server downloads its CA's CRL every morning at 9. The CA publishes a fresh CRL at 8:30 each morning, so a certificate revoked at 8:15 today is already on it; one revoked at 8:45 waits until tomorrow's.

When a client presents that certificate at 10, the mail server finds its serial number in the fresh **CRL** and refuses it: here the list was new enough to catch it.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. An OCSP query now is the only right pick. Sunday's CRL is the tempting trap (made before the revocation); the chain check is the second (revoking changes no signature). The expiry date is months away.
