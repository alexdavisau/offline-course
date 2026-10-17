+++
key = "monitor-owner-schedule"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?(schedul(e|ing)|when\s+it\s+runs)(\s+part)?'''
match = "regex"
hint = "the rule is right and someone reads the alerts. What decides when a fault is found?"
+++
# Monitors: rules, a schedule and an owner

## Concept

A **monitor** groups the rules for one asset and runs them for you. Four parts must all work:

1. the **rule**: the test;
2. the **threshold**: how much failure is tolerated;
3. the **schedule**: how often it runs;
4. the **owner**: a named person who gets the results and acts on them. Sending results to that person is the monitor's **routing**.

Break any one and the monitor protects nothing. A perfect rule that alerts a dead inbox is the same as no rule. **Silence is not health.** (In Alation, this is a *Data Quality monitor*.)

## Example

A gym's monitor on `visits`:

![A monitor on visits: two rules with thresholds, a nightly schedule, and an owner field set to a shared inbox last opened in March.](assets/monitor-setup.png)

| Part | Set to |
|---|---|
| Rules | `member_id` is not blank (at least 99%); `visit_date` not in the future (100%) |
| Schedule | every night at 02:00 |
| Owner | frontdesk@, a shared inbox, last opened in March |

The rules and schedule are fine, but nobody reads the alerts: the **owner** part is broken.

## Try it

A café monitor has the right rule and threshold. Its alerts go straight to Rosa, who reads them the same day. But it runs only on the 1st of each month, so a fault that started on the 2nd went unseen for four weeks.

Which of the four parts is broken? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be schedule (also accepted: the schedule, scheduling, when it runs). Rule, threshold, owner and routing fail.
