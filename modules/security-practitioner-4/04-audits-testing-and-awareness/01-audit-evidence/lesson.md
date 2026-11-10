+++
key = "audit-evidence"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin's auditor is checking that every cold-room alarm is answered within 10 minutes. Ben spends half an hour describing how the night shift handles them, and she asks what happens when nobody is on site. Hugo then signs a letter for her: every alarm in the past year was answered in time. Next week she'll pull 25 alarms from the log herself.

What kind of evidence is Hugo's letter?"""
hint = "Hugo has put his name to it. Has anyone checked it yet?"

[[check.items.options]]
text = "an interview record, as Hugo is the one asked"
why = "An interview is a conversation with follow-up questions: Ben's half hour. Hugo handed over a statement."

[[check.items.options]]
text = "an assertion, for the log to bear out or not"
correct = true
why = "Management's own written claim that a control works is an assertion. The 25 alarms she pulls are what test it."

[[check.items.options]]
text = "a questionnaire answer, as it's in writing"
why = "A questionnaire puts the same written questions to many people. Hugo wrote one statement of his own."

[[check.items.options]]
text = "a sample, as it covers the whole year's alarms"
why = "A sample is records the auditor picks and checks herself. Hugo's letter checks nothing: it claims."

[[check.items]]
label = "Item 2"
question = """Tom's note on Friday's attack on the finance team:

```
WHO     a group seen hitting two
        other freight firms
WITH    a fake invoice, a macro
        in the attachment
FROM    invoice-desk.example,
        at 203.0.113.80
AGAINST Kenji's mailbox
```

Which reference source is the note laid out by?"""
hint = "the lines aren't steps in time. What does each one describe?"

[[check.items.options]]
text = "the Cyber Kill Chain, read top to bottom"
why = "The Kill Chain orders an attack's stages. These lines aren't stages: each describes a different side of one event."

[[check.items.options]]
text = "MITRE ATT&CK, one technique per line"
why = "ATT&CK names tactics and techniques. Only the WITH line is a technique; the rest say who, from where and against whom."

[[check.items.options]]
text = "the intelligence life cycle's collection step"
why = "The life cycle is how intelligence work is run, round after round. It doesn't describe one attack."

[[check.items.options]]
text = "the Diamond Model, its four points filled in"
correct = true
why = "Who, with what, from where and against whom: adversary, capability, infrastructure and victim, the Diamond Model's corners."

[[check.items]]
label = "Item 3"
question = """Tom writes up the same attack's steps for Hollin's auditor, now it's cleaned up:

```
1 Initial access  T1566
  (the invoice attachment)
2 Execution       T1204
  (Kenji opened the file)
3 Persistence     T1053
  (a scheduled task, found and removed)
```

Which reference source does he map each step to?"""
hint = "the steps are in order, but look at what each one is labelled with."

[[check.items.options]]
text = "MITRE ATT&CK's tactics with their techniques"
correct = true
why = "Initial access, execution and persistence are ATT&CK tactics, and T1566, T1204 and T1053 are its technique IDs."

[[check.items.options]]
text = "the Cyber Kill Chain, as the steps are in order"
why = "They are in order, but the Kill Chain's stages have their own names (delivery, exploitation, installation) and no IDs."

[[check.items.options]]
text = "the Diamond Model's capability corner"
why = "The Diamond would put all three in one corner, capability, beside who did it, from where and to whom."

[[check.items.options]]
text = "an interview with Kenji, written up as steps"
why = "Kenji may have told Tom what he did, but the labels and IDs come from a reference source."
+++
# Gathering audit evidence

## Concept

An audit rests on evidence, gathered four ways:

- **Sampling**: the auditor picks some records from a larger set, checks each, and judges the whole set by them.
- **Questionnaires** (surveys): the same written questions, answered by many people.
- **Interviews**: a conversation, with follow-up questions.
- **Assertion**: management's own statement that a control is in place. It's a claim to test, not proof.

Three **reference sources** organise what's known about an attack:

- **MITRE ATT&CK** and the **Cyber Kill Chain** (Security basics' **Threat intelligence and frameworks**). ATT&CK names **tactics** (a step's goal, such as initial access) and **techniques** (how, each with an ID, such as T1566 for phishing). The Kill Chain is seven stages in order, from reconnaissance to actions on objectives.
- The **Diamond Model of Intrusion Analysis**: each event has four linked corners, **adversary**, **capability**, **infrastructure** and **victim**. Analysts pivot from a known corner to the others.

## Example

A dental practice's auditor is told every change to a patient record is approved. From the year's 1,200 changes she picks 30 and finds an approval for each.

Checking a selection to judge the whole set: that's **sampling**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A manager's signed letter to an auditor |
| 2 | An analyst's note on one attack |
| 3 | The same attack's steps, with IDs |

Item 1: an assertion is the only right pick. An interview record is the tempting trap, but the interview was Ben's half hour of questions and answers; Hugo's letter is a claim, which the 25 alarms will test. A questionnaire goes to many people, and a sample is records the auditor checks herself.

Item 2: the Diamond Model is the only right pick: who, with what, from where and against whom are its four corners. MITRE ATT&CK is the tempting trap, but only the WITH line is a technique. The Kill Chain orders stages, and the intelligence life cycle runs intelligence work.

Item 3: MITRE ATT&CK is the only right pick: the labels are its tactics and the IDs its techniques. The Kill Chain is the tempting trap, because the steps are in order, but its stages have other names and no IDs. The Diamond would file all three under capability, and an interview is a way of gathering, not a model.
