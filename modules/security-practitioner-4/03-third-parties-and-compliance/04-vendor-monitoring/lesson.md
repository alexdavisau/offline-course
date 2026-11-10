+++
key = "vendor-monitoring"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin wants proof that the payroll provider's controls have been checked this year. The provider's contract has no clause letting Larkspur inspect it, and it turns down visits. It sends every customer its filled-in security questionnaire, and each year an outside audit firm reports on how its controls held up over twelve months.

What should Rosa give Hollin?"""
hint = "Larkspur can't go in itself. Whose word would Hollin trust: the provider's, Larkspur's, or someone independent?"

[[check.items.options]]
text = "the provider's own completed questionnaire"
why = "A questionnaire is the provider describing itself. Useful, but nobody independent has checked the answers."

[[check.items.options]]
text = "Larkspur's own record of payroll's uptime"
why = "Service-level monitoring shows whether payroll stayed up, not whether its controls work."

[[check.items.options]]
text = "the independent auditor's latest findings"
correct = true
why = "An outside auditor's report on the provider's controls is a compliance attestation: independent proof, when Larkspur can't audit it itself."

[[check.items.options]]
text = "a pen test of it by a firm Larkspur hires"
why = "Testing the provider's systems needs its permission, which the contract doesn't give, and one test shows a moment, not a year of controls."

[[check.items]]
label = "Item 2"
question = """A security firm will test the tracking site next week. The SOW gives the fee, the dates and the report. Ana wants it written down that booking's servers are off-limits, that nothing runs during the 7 am rush, who the firm rings if the site falls over, and when it must stop.

Where does that belong?"""
hint = "the SOW already covers what the firm delivers. What covers how it may behave while it tests?"

[[check.items.options]]
text = "an NDA, as the firm will see Larkspur's systems"
why = "An NDA keeps what the firm sees secret. It says nothing about which systems it may test, or when."

[[check.items.options]]
text = "rules of engagement, signed before the test starts"
correct = true
why = "Scope, times, methods, contacts and when to stop, agreed and signed before testing starts: rules of engagement."

[[check.items.options]]
text = "an SLA that the tracking site stays up during the test"
why = "An SLA is a service level with a remedy. Ana's list is about the testers' limits, not uptime."

[[check.items.options]]
text = "the firm's MSA, which caps what it pays for damage"
why = "The MSA's liability terms say who pays if things go wrong, not what the testers may touch."

[[check.items]]
label = "Item 3"
question = """During an access review, Tom finds a working VPN account for the firm that maintained Larkspur's old phone system. The contract ended two years ago, but nobody removed the account, and nobody now at Larkspur knew the firm had a way in.

What would have flagged it long before?"""
hint = "the firm isn't the problem; Larkspur forgot it. What keeps every supplier, and what each can reach, in one place?"

[[check.items.options]]
text = "a right-to-audit clause in the firm's contract"
why = "An audit clause lets Larkspur inspect the firm. The gap is in Larkspur's own records of who can get in."

[[check.items.options]]
text = "a yearly security questionnaire to each vendor"
why = "A questionnaire only reaches vendors Larkspur remembers. Nobody remembered this one."

[[check.items.options]]
text = "service-level monitoring of the phone system"
why = "It would watch the old service's uptime, and stop when the service did. The VPN account outlived both."

[[check.items.options]]
text = "a vendor registry of what each one can reach"
correct = true
why = "A list of every vendor, what it can reach, its owner and its review date shows a vendor still holding access after its contract ends."
+++
# Watching your vendors

## Concept

Signing isn't the end of checking. The exam's ways to keep watching a vendor:

- **Vendor registry**: every vendor, what it can reach or holds, its owner and its next review.
- **Vendor assessment**: checking a vendor's security, by **questionnaire** (what it says about itself), evidence of its internal audits, or a test.
- **Right to audit**: a contract clause letting you, or an auditor you choose, inspect its controls and records.
- **Compliance attestation**: an independent auditor's report or certificate saying its controls meet a standard. You rely on it when you can't audit a vendor yourself.
- **Service-level monitoring**: measuring the service against its SLA yourself, not just reading the vendor's figures.
- **Penetration testing**: of the vendor, if the contract allows, or by a vendor, of you.

Any test needs **rules of engagement**: scope, dates and times, methods, contacts and when to stop, signed before it starts.

## Example

A local council's library uses an online loans system. Its contract lets the council inspect the supplier's controls once a year, on 30 days' notice. This year the council's auditor spends two days at the supplier.

The council is using its **right to audit**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Proof about a vendor that refuses visits |
| 2 | Limits on a test of the tracking site |
| 3 | A forgotten vendor's way in |

Item 1: the outside auditor's report, a compliance attestation, is the only right pick. The questionnaire is the tempting trap, but it's the provider's own word. Uptime records don't show controls, and a pen test would need the provider's permission, which the contract doesn't give.

Item 2: rules of engagement are the only right pick. The SLA is the tempting trap, but Ana's list limits what the testers do, not how well a service runs. An NDA covers secrecy, and the MSA covers who pays.

Item 3: a vendor registry is the only right pick. A questionnaire is the tempting trap, but it reaches only the vendors Larkspur remembers. An audit clause inspects the vendor, and service-level monitoring watches a service that has ended.
