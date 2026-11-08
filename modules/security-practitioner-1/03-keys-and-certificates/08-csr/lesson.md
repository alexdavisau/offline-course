+++
key = "csr"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Ana needs a new certificate for the booking site. She has run the tool on the booking server, and its folder now holds:

```
booking.key   private key
booking.csr   signing request
```

The CA's web form asks her to upload what it needs. What does she send?"""
hint = "which of the two files would be safe for anyone at all to see?"

[[check.items.options]]
text = "`booking.key`, protected by a password she reads to the CA over the phone"
why = "The private key goes to nobody, the CA included. Sending a key by one route and its password by another is for sharing a symmetric key; here nothing needs sharing."

[[check.items.options]]
text = "both files, so the CA can check that they match"
why = "The CSR is signed with the private key, which already proves she holds it. The key itself never has to leave the server."

[[check.items.options]]
text = "`booking.csr` only, since it holds nothing secret"
correct = true
why = "The CSR holds the public key and the names, signed with the private key. That's everything the CA needs to sign her certificate."

[[check.items.options]]
text = "nothing yet: the CA makes a new key pair and emails her both keys"
+++
# Asking for a certificate

## Concept

Getting a certificate from a CA takes four steps:

1. Make a **key pair** on the server that will use it. The private key stays there.
2. Make a **certificate signing request** (**CSR**): the public key and the names to cover, signed with the private key to prove you hold it.
3. Send the CSR to the CA. It checks that you control those names, then signs a certificate holding your public key and names.
4. Install the certificate beside the private key.

The private key never leaves the server, not even to the CA: a key someone else has seen can't prove you alone hold it.

A **wildcard** name such as `*.radio.example` covers exactly one label, the part between two dots, in place of the `*`: `news.radio.example`, but neither `radio.example` itself nor `a.news.radio.example`.

## Example

A dental practice's IT contractor sent the CA a CSR for `book.dentist.example`. The next day the CA's email arrives with an attachment, `book.dentist.example.crt`.

That's the **signed certificate**: the practice's own public key and name, now signed by the CA. It's installed beside the private key, which never moved.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The CSR alone is the only right pick. Sending the private key with a phoned password is the tempting trap (no one needs the private key); both files is the second (the CSR's own signature proves she holds the key). A CA making and emailing the key pair means someone else has seen the private key.
