+++
key = "email-authentication"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin Pharma received an email with `From: accounts@larkspur-freight.example` asking it to send payments to a new bank account. It came from the attacker's own server, whose envelope sender was `bounce@ledger-mail.example`, a domain the attacker owns. SPF passed, for that domain.

At the time, Larkspur published an SPF record and nothing else. What would have let Hollin's server refuse the message?"""
hint = "SPF passed, so whose record did it read, and who told Hollin's server what to do with a message like this?"

[[check.items.options]]
text = "ending Larkspur's SPF record with `-all` instead of `~all`"
why = "Larkspur's SPF record was never read: SPF checked the envelope sender's domain, ledger-mail.example, and passed."

[[check.items.options]]
text = "signing all of Larkspur's real mail with DKIM, at its mail server"
why = "It proves which messages are Larkspur's, but without a published policy nothing tells Hollin's server to refuse a message that has no Larkspur signature."

[[check.items.options]]
text = "a BIMI record, so that Larkspur's real mail shows its logo in inboxes"
why = "A logo marks real mail for people who notice it; it refuses nothing, and BIMI only works on top of an enforced DMARC policy."

[[check.items.options]]
text = "a DMARC record for larkspur-freight.example with `p=reject`"
correct = true
why = "DMARC needs SPF or DKIM to pass for a domain aligned with the From: line. ledger-mail.example isn't larkspur-freight.example, so the message fails, and the policy asks Hollin's server to reject it."

[[check.items]]
label = "Item 2"
question = """Larkspur is moving its invoices to a billing service. The service's servers will send with `From: accounts@larkspur-freight.example`, but use their own bounce address, at `bounce.billhost.example`, as the envelope sender.

Sam plans to move Larkspur's DMARC policy from `none` to `quarantine` next month. What must change first, so the invoices don't land in spam and the protection still comes?"""
hint = "which domain does each check look at, and does that domain match the From: line?"

[[check.items.options]]
text = "add the billing service's servers to Larkspur's own SPF record"
why = "SPF checks the envelope sender's domain, bounce.billhost.example, so Larkspur's record isn't even read for these invoices."

[[check.items.options]]
text = "have the service sign the invoices with DKIM as larkspur-freight.example"
correct = true
why = "A DKIM signature with d=larkspur-freight.example passes and aligns with the From: domain, so DMARC passes, and the policy stays in force for everyone else."

[[check.items.options]]
text = "keep Larkspur's DMARC policy at `none` for as long as the service is used"
why = "The invoices arrive, but so does every spoofed message: the protection never comes."

[[check.items.options]]
text = "publish a BIMI record, so customers can see at a glance that the invoices are real"
why = "BIMI shows a logo only on mail that already passes DMARC, so it can't rescue failing invoices."
+++
# Email authentication

## Concept

An email's **From:** line can say anything. Records the sender's domain publishes in DNS let receivers check it:

| Record | What it does |
|---|---|
| **SPF** | lists the servers that may send for a domain, checked against the **envelope sender** (the hidden bounce address), not the From: line |
| **DKIM** | a signature over headers and body; the public key is in DNS. A change to the body or a signed header breaks it |
| **DMARC** | the From: domain's **policy** for failing mail: `none` (just report), `quarantine` (suspect, often spam) or `reject`. Mail passes when SPF or DKIM passes **for a domain aligned with the From: domain** |
| **BIMI** | shows the brand's logo in the inbox, only when DMARC is enforced: reject, or quarantine on all failing mail |

Without alignment, a spoofer could pass SPF with their own domain.

## Example

A bakery's SPF record lists its own mail server and its online-order service. A scammer sends "your order is delayed" emails from a hired server, with the bakery's address as both the From: line and the bounce address. The hired server isn't listed, so **SPF fails**. The bakery's DMARC policy is `quarantine`, so most receivers put the emails in spam.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A spoof that passed SPF with the attacker's own domain |
| 2 | Getting a sending service's mail to pass DMARC |

Item 1: a DMARC record with `p=reject` is the only right pick: alignment fails, and the policy asks for rejection. A stricter SPF ending is the tempting trap (Larkspur's SPF record was never read); DKIM signing alone tells receivers nothing to do; BIMI refuses nothing.

Item 2: DKIM signing as larkspur-freight.example is the only right pick: it aligns with the From: domain. Adding the service to Larkspur's SPF record is the tempting trap (SPF checks the service's own bounce domain); staying at `p=none` never brings the protection; BIMI needs DMARC to pass first.
