+++
key = "preventive-or-detective"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|the)\s+)?(preventive|preventative|prevention)(\s+(one|control|kind))?|(it\s+)?prevents(\s+it)?'''
match = "regex"
hint = "did the bad value ever get into the table?"
+++
# Preventive or detective

## Concept

Every control acts at one of two moments:

- A **preventive** control stops a bad value getting in: a form that refuses it, or a setting that corrects it before it's saved.
- A **detective** control finds a bad value after it's in, so someone can fix it: a report, or a check on a schedule.

The test: **did the bad value ever get in?** If not, the control prevented it.

The monitors in **Data quality** are detective controls: they find faults already in the table. Prevent what you can, and detect the rest. Most standards need both kinds.

## Example

A bike-hire scheme:

- The app **refuses** a hire when the card on file has expired. No hire with a dead card is ever recorded: **preventive**.
- A **nightly report** lists bikes that weren't docked by midnight, and staff go and find them. The problem has already happened: **detective**.

## Try it

Suppose the café's loyalty sign-up form turned every email into lower case before saving it.

Is that control preventive or detective? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be preventive (also accepted: preventative, prevention, a preventive control, it's preventive, it is preventive, it prevents it). Detective, detection and hedged answers such as "preventive or detective" fail.
