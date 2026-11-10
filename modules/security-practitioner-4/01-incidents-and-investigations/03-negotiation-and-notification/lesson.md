+++
key = "negotiation-and-notification"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """On Saturday an email reaches Margaret Osei, Larkspur's managing director: the senders say they've copied the booking customer table, and will publish it unless Larkspur pays 4 bitcoin by Wednesday. Tom has confirmed the copy is real.

Before anyone replies, who should be deciding what happens next?"""
hint = "the reply is a business and legal decision, and someone else's policy may set the rules. Which roster covers all of that?"

[[check.items.options]]
text = "Tom and Sam on their own, since it's a technical attack and they know the systems"
why = "Whether and how to answer is a business and legal decision. Tom and Sam supply the facts; they don't make the call."

[[check.items.options]]
text = "Margaret and a professional ransom negotiator, keeping the circle as small as possible"
why = "A small circle sounds safe, but with no lawyer nobody checks sanctions or the law, and the insurer's policy may name its own negotiator."

[[check.items.options]]
text = "Margaret, legal counsel and the cyber insurer, with Tom briefing them on the facts"
correct = true
why = "An executive makes the decision, legal counsel covers the law and sanctions, the insurer's policy may set who negotiates and what's covered, and Tom gives them the facts."

[[check.items.options]]
text = "the police first, and nobody else until they say what to do"
why = "Reporting the crime is right, but police don't run the company's response, and waiting for them leaves no one deciding."

[[check.items]]
label = "Item 2"
question = """The insurer's specialists trace the wallet in the demand: it belongs to a group on Australia's consolidated sanctions list. Kenji, the finance officer, points out that paying would still cost less than a week of lost bookings.

Why does who owns the wallet matter most?"""
hint = "Kenji's sums may well be right. What does paying this particular group turn the payment into?"

[[check.items.options]]
text = "a listed group is more likely to publish the data anyway"
why = "Any group may publish after being paid; that's true whoever owns the wallet, and it isn't the main problem here."

[[check.items.options]]
text = "the insurer can't recover a payment once it reaches that group"
why = "No payment to any attacker can be recovered. That isn't what makes this group different."

[[check.items.options]]
text = "listed groups always ask for more, so Kenji's figures are out"
why = "Nothing says Kenji's sums are wrong. The problem is who would receive the money."

[[check.items.options]]
text = "making a payment to them can itself be a criminal offence"
correct = true
why = "Paying a sanctioned person or group can be an offence under sanctions law, whatever the payment saves. Legal counsel has to rule on it first."

[[check.items]]
label = "Item 3"
question = """The copied table holds booking customers' names, addresses, phone numbers and driver's licence numbers. Rosa Delgado, the privacy officer, judges that serious harm to those customers is likely.

Under the Notifiable Data Breaches scheme, who must Larkspur tell, and when?"""
hint = "two other deadlines in the Concept are 72 hours, and neither is this scheme's. Who does this scheme protect?"

[[check.items.options]]
text = "the OAIC only, within 72 hours of becoming aware, as GDPR has it"
why = "72 hours is GDPR's deadline for the EU's supervisory authorities. The Australian scheme says as soon as practicable, and the customers must be told too."

[[check.items.options]]
text = "the OAIC and the affected customers, as soon as practicable"
correct = true
why = "Once a breach is likely to cause serious harm, the scheme requires notice to the OAIC and to the people affected, as soon as practicable."

[[check.items.options]]
text = "nobody yet: the scheme gives 30 days before telling anyone"
why = "30 days is the most a suspected breach can take to assess. Rosa has already assessed it, so notice is due now."

[[check.items.options]]
text = "the Australian Signals Directorate, within 72 hours of the breach"
why = "The 72-hour report to the Australian Signals Directorate is for ransomware payments, and Larkspur hasn't paid."
+++
# Negotiation and notification

## Concept

**Negotiation** is any contact with the attacker, such as answering a ransom demand. Executives decide, with **legal counsel** and the **cyber insurer** (whose policy may set who negotiates), never IT alone. Paying funds crime and guarantees nothing: the data may leak anyway. Paying a **sanctioned** person or group can itself be an offence. Since mid-2025, an Australian business with turnover over $3 million that pays a ransom must report it to the Australian Signals Directorate (ASD) within 72 hours (check the current rules with ASD).

**Notification** tells staff, customers, partners and, for a crime, **law enforcement**. Some notice is **mandatory**:

- Australia's **Notifiable Data Breaches** (NDB) scheme: assess a suspected breach within 30 days; if serious harm is likely, tell the OAIC (the regulator) and the people affected as soon as practicable.
- The EU's GDPR: tell the supervisory authority within 72 hours, where feasible.

## Example

A recruitment agency's candidate files are stolen, with a demand for payment. Its directors meet their lawyer and insurer before anyone replies. The group turns out to be sanctioned, so paying is off the table. The agency reports the crime to police and, as the CVs hold addresses and dates of birth, tells the OAIC and every candidate.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Who decides before anyone replies to the demand |
| 2 | Why the wallet's owner matters |
| 3 | Who must be told under the NDB scheme, and when |

Item 1: Margaret, legal counsel and the insurer, briefed by Tom, is the only right pick. Margaret and a negotiator is the tempting trap: no lawyer to check sanctions or the law, and the insurer may name its own negotiator. Tom and Sam alone, or the police and nobody else, leave the decision with the wrong people.

Item 2: that paying can be an offence is the only right pick. The others are true of any group, or not true at all.

Item 3: the OAIC and the customers, as soon as practicable, is the only right pick. 72 hours belongs to GDPR and to ransom payment reports; 30 days is for assessing, which Rosa has done.
