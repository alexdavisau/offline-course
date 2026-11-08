+++
key = "data-life-cycle-and-compliance"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Rosa already treats every Hollin delivery record as health information and personal information. Hollin pays Larkspur by monthly invoice, so no delivery record holds card or bank details. Today's new record is a delivery to a patient born on 14 June 2014, with her mother named as the contact.

Which category does this record add to what Rosa already applies?"""
hint = "work out the patient's age on 3 November 2026."

[[check.items.options]]
text = "financial data: someone pays for every delivery"
why = "Hollin pays by invoice, and the record holds no card or bank details."

[[check.items.options]]
text = "legal data: her mother acts on her behalf"
why = "A parent named as the contact doesn't make it legal data, which is contracts and court matters. Her age adds the category."

[[check.items.options]]
text = "intellectual property: the medicine is Hollin's own"

[[check.items.options]]
text = "child or minor data: she hasn't yet turned 18"
correct = true
why = "She's 12, so her record is a minor's, which brings stricter rules, such as a parent's consent, on top of health and personal."

[[check.items]]
label = "Item 2"
question = """Rosa traces how a list of 200 patients' addresses reached a stranger. The booking system made the list and keeps it in its database, both as designed. On Friday, two days after the list was made, Lucia's team exported it and emailed it to the courier firm that covers Darwin, mistyping the firm's address. The retention schedule keeps such lists for 30 days.

At which stage of the life cycle did the control fail?"""
hint = "the list was made and stored as designed, and it was within its 30 days."

[[check.items.options]]
text = "distribution: sharing it beyond Larkspur failed"
correct = true
why = "Sharing it outside the team that held it is distribution, and that's where a control, such as an approved transfer instead of a typed address, was missing."

[[check.items.options]]
text = "creation: the list should never have been made"

[[check.items.options]]
text = "retention: it was kept long enough to be sent on"

[[check.items.options]]
text = "disposal: it should have been deleted before Friday"
why = "The list was within its 30 days, so keeping it broke no rule. It leaked when it was sent."
+++
# Data life cycle and compliance

## Concept

Data has a **life cycle**: **creation** (collected or made), **management** (stored, used and secured), **distribution** (shared beyond the team that holds it), **retention** (kept as long as the rules require) and **disposal** (destroyed when that time is up). Each control belongs to a stage: a leak while sharing is a distribution failure.

**Compliance** sorts data by the rules that apply to it: **health data**, **personal information**, **financial** data (cards, bank accounts), **child or minor data** (stricter rules, often a parent's consent), **intellectual property** (designs, methods, code) and **legal data** (contracts, court matters). One record can fall into several categories, and each adds its own duties. Industry **standards** bind by contract, not law: anyone storing card numbers must meet the card industry's data security standard, whatever the local law says.

In Australia, the Privacy Act treats health information as personal information with extra protection; Europe's GDPR makes it a special category.

## Example

A dental practice keeps a patient's x-rays, which show her teeth and name her, and her payment card on file for the account.

That one record is **health data**, **personal information** and **financial** data at once, with each category's rules applying.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The compliance category a minor's record adds |
| 2 | The life-cycle stage where a leak happened |

Item 1: child or minor data is the only right pick: born on 14 June 2014, the patient is 12 on 3 November 2026. Legal data is the tempting trap (a parent as contact isn't a legal matter); the record holds no financial data, and a medicine named in a delivery record isn't intellectual property. Item 2: distribution is the only right pick: the list leaked when it was emailed outside Larkspur. Disposal is the tempting trap (the list was within its 30 days); creation and retention went as designed.
