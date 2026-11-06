+++
key = "pki-and-trust"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Ana's new staging site, `stage.larkspur-freight.example`, has a certificate issued by **Larkspur Internal CA**. Staff laptops open it with no warning. When Ana shows it on a customer's phone, the browser warns that it can't verify the certificate.

Why the difference?"""
hint = "the same certificate works on one device and not on another. What differs between the devices, not the certificate?"

[[check.items.options]]
text = "the certificate has expired, and phones check dates more strictly than laptops"
why = "Every browser checks the dates, so an expired certificate would warn on the staff laptops too: they're checking the same certificate."

[[check.items.options]]
text = "the certificate is self-signed, so only Larkspur's own devices accept it"
why = "Its issuer is Larkspur Internal CA, not the site itself, so it does have a chain. The question is where that chain ends."

[[check.items.options]]
text = "the customer's phone doesn't support the TLS version the site uses"

[[check.items.options]]
text = "its chain ends at Larkspur's internal root, which only the staff laptops trust"
correct = true
why = "An internal CA is trusted only where its root has been installed. IT added it to the staff laptops' trusted stores; a customer's phone only has public CAs' roots."
+++
# Chains of trust

## Concept

A certificate binds a name to a public key, and is signed by a **certificate authority** (CA). No browser knows every CA, so trust runs along a **chain**:

- a **root** CA signs its own certificate, which ships in browsers' and operating systems' **trusted stores**: the **root of trust**;
- the root signs an **intermediate** CA's certificate; the intermediate signs sites' certificates, so the root can stay offline;
- the site's own certificate is the **leaf**.

The browser checks each signature up the chain. If it ends at a root in its store, the site is trusted.

- **Third-party** (public) CA: its roots are in every browser.
- **Internal** CA: an organisation's own, trusted only by devices given its root.
- **Self-signed**: a leaf signed by its own key, with no chain above it: nothing trusts it unless told to.

## Example

A sports club's website uses a **self-signed** certificate that the club's volunteer made in a minute.

Every visitor's browser warns: the certificate vouches for itself, there's no chain to follow, and no store holds it. It encrypts the connection, but nothing proves the site is the club's.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The internal root, present on staff laptops but not on the phone, is the only right pick. Expired is the tempting trap (it would warn everywhere); self-signed is the second (the issuer is the internal CA, so there is a chain). A TLS version problem would fail the connection, not warn about verifying the certificate.
