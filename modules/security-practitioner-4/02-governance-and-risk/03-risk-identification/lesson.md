+++
key = "risk-identification"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """An entry in Larkspur's risk register:

```
RISK 17  staff pay a fake
         supplier's invoice
Owner    Kenji Mori, finance
Current  bank-detail changes
         confirmed by phone, on a
         number on file
Score    L2 × I5 = 10, medium
KRI      awareness emails sent
         to finance each month
Review   quarterly, last 6 Oct
```

What is wrong with it?"""
hint = "if fake invoices started arriving twice as often, which line would show it?"

[[check.items.options]]
text = "the KRI counts effort, not rising risk"
correct = true
why = "The emails go out whether fraud attempts rise or fall. A KRI such as fake invoices caught each month would warn that the risk is growing."

[[check.items.options]]
text = "a finance officer can't own a fraud risk"
why = "Kenji runs the payments the risk is about and can change how they're checked. He's a sound owner."

[[check.items.options]]
text = "its score leaves out the phone check"
why = "Likelihood 2, unlikely, already reflects the phone check. The score and the mitigation agree."

[[check.items.options]]
text = "a quarterly review is too rare for it"
why = "A medium risk reviewed quarterly, last in October, is on time. The fault is elsewhere."

[[check.items]]
label = "Item 2"
question = """Another entry:

```
RISK 23  Brisbane depot's fire
         panel is out of support
Owner    Lena Morris, night
         supervisor
Current  monthly panel test
Score    L3 × I5 = 15, high
Treat    replace the panel,
         $40,000
KRI      faults logged a month
Review   monthly, last 27 Oct
```

What is wrong with it?"""
hint = "the treatment has a price. Who on this entry could agree to spend it?"

[[check.items.options]]
text = "the KRI should count fire drills held"
why = "Drills held measure activity. Faults logged on an unsupported panel rise as it fails, which is what a KRI should show."

[[check.items.options]]
text = "a high risk needs a review each month"
why = "It has one: monthly, last on 27 October."

[[check.items.options]]
text = "Lena can't commit $40,000 to the fix"
correct = true
why = "An owner needs the authority and budget to treat the risk. A night supervisor can't approve a $40,000 replacement, so the risk will wait on nobody."

[[check.items.options]]
text = "no current mitigation is on record"
why = "The monthly test is recorded. It doesn't fix the panel, but it's there."

[[check.items]]
label = "Item 3"
question = """A third entry:

```
RISK 31  a depot laptop is stolen
         with delivery data on it
Owner    Tom Ellery, IT and
         security lead
Current  (none listed)
Score    L1 × I4 = 4, low
Treat    accept
KRI      laptops reported lost
         or stolen a quarter
Review   quarterly, last 6 Oct
```

What is wrong with it?"""
hint = "laptops ride in trucks all day. What makes this one rare?"

[[check.items.options]]
text = "Tom isn't senior enough to accept it"
why = "As IT and security lead, Tom can answer for a risk to depot laptops. The question is what his acceptance rests on."

[[check.items.options]]
text = "its rare rating has no control listed"
correct = true
why = "Rare, for laptops in trucks, with no control listed: nobody can check the score, or notice when whatever made it rare lapses."

[[check.items.options]]
text = "losses a quarter measure only activity"
why = "Laptops lost or stolen is the risk itself happening; a rise shows it growing. That's a fair KRI."

[[check.items.options]]
text = "a low risk shouldn't be reviewed at all"
why = "Every entry is reviewed on a cycle. Quarterly, last in October, is on time."
+++
# Finding and owning risks

## Concept

Security basics' **Project: Larkspur's risk register** kept the list. The exam asks where its entries come from, and what makes one sound:

- **Asset identification** comes first: you can't see risks to things you don't know you have (**Query the inventory**).
- **Stakeholder ownership**: each risk has an owner with the authority and budget to treat it, not just the person nearest it.
- The **current mitigations** are the controls already in place. They're recorded so the score can be checked against them, and noticed if they lapse.
- A **key risk indicator** (Security basics' **Measuring security**) must track the risk itself rising, not how busy the team is.
- The register is **communicated** to the people it affects, and **reviewed** on a set cycle and after any big change.

An entry can have every field filled in and still be unsound. (Amounts in this chapter are Australian dollars.)

## Example

A dental practice's register lists "patient records lost in a ransomware attack". Its KRI is "staff trained this year".

Training is effort, and the count goes up whether attacks rise or not. **Phishing emails reaching inboxes each week** would track the risk itself.

## Try it

Read the three entries, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | An invoice fraud entry |
| 2 | A fire panel entry |
| 3 | A stolen laptop entry |

Item 1: the KRI is the only right pick: emails sent measure effort. The score is the tempting trap, but likelihood 2 already reflects the phone check. Kenji is a sound owner, and the review is on time.

Item 2: the owner is the only right pick: a night supervisor can't commit $40,000. The KRI is the tempting trap, but faults logged do track the risk; drills held would be effort. The entry has a monthly review and a recorded mitigation.

Item 3: the score is the only right pick: rare, with nothing listed to make it so. The owner is the tempting trap, but Tom can answer for it; the KRI tracks the risk itself, and the review is on time.
