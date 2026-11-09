+++
key = "guardrails-and-risks"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Larkspur's leaver job runs unattended at 02:00 and normally disables one or two accounts. Last month the HR export arrived with its status column blank, the job read every blank as a leaver, and 140 accounts were disabled before the drivers' 05:00 shift.

Tom wants the job to keep disabling each night's leavers with nobody awake. Which guardrail would have stopped that night on its own?"""
hint = "it must still let a normal night's one or two through, with nobody there. Which guardrail tells 140 from 2 by itself?"

[[check.items.options]]
text = "a dry run: the job lists the accounts it would disable and changes nothing"
why = "A dry run changes nothing on any night, so the usual leavers would never be disabled either, unless someone reads the list and runs it for real."

[[check.items.options]]
text = "an approval step: someone confirms the night's list before the job acts"
why = "Someone would have to be awake every night to confirm, and Tom wants the job unattended."

[[check.items.options]]
text = "a change limit: the job stops if more than five accounts would be changed"
correct = true
why = "A normal night's one or two pass under the limit, and a night of 140 stops before anything changes, with nobody awake."

[[check.items.options]]
text = "a narrowed scope: the job may touch staff accounts only, never admin ones"
why = "The 140 were staff accounts, so a staff-only scope lets every one of them through."

[[check.items]]
label = "Item 2"
question = """Sam's patch job restarts booking's three servers, bkg-01 to bkg-03, in the change window Hugo's board approved that afternoon. A typo in its host pattern matched every server whose name starts with b, so the job also restarted backup-01, in the middle of the nightly backup. Four servers restarted in all.

Which guardrail fits this failure?"""
hint = "the board had approved the change, and four is a small number. What would have kept the job off backup-01 altogether?"

[[check.items.options]]
text = "a narrowed scope: a fixed list of the three servers the job may restart"
correct = true
why = "The job should only ever touch bkg-01 to bkg-03. With a fixed list of them, a bad pattern can't reach backup-01."

[[check.items.options]]
text = "an approval step: Hugo's board signs off each run before the job starts"
why = "The board had approved the change that afternoon. An approval checks the plan, not the typo in the job's pattern."

[[check.items.options]]
text = "a change limit: the job stops if it would restart more than five servers"
why = "Four servers is under a limit of five, so the job would still have restarted backup-01."

[[check.items.options]]
text = "a dry run: the job lists the servers it would restart before the real run"
why = "A list helps only if someone reads it, every run. The real run still restarts whatever the pattern matched, so the next typo gets through on a night nobody looks. A fixed list keeps the job off backup-01 whoever is watching."

[[check.items]]
label = "Item 3"
question = """All of Larkspur's nightly jobs run from one scheduler on one virtual machine, ops-01, with no standby. Last Tuesday ops-01's disk filled up, and none of that night's jobs ran: no backups checked, no leavers disabled, no drift put back.

Which process risk did that night show?"""
hint = "count how many things had to fail for every job to stop."

[[check.items.options]]
text = "technical debt: quick fixes to the jobs that nobody has gone back to tidy"
why = "Untidied quick fixes make jobs fragile one by one. Here nothing was wrong with any job: the one machine they all need went down."

[[check.items.options]]
text = "complexity: so many jobs depending on each other that failures spread"
why = "No job failed because of another: every job lost the same machine at once."

[[check.items.options]]
text = "financial: what a second scheduler would cost against what it saves"
why = "Cost is a consideration when deciding, not the failure the night showed."

[[check.items.options]]
text = "a single point of failure: one machine whose loss stops all the jobs"
correct = true
why = "One machine failed and every nightly job stopped with it. That's a single point of failure: add a standby, or a second scheduler."
+++
# Guardrails and risks

## Concept

Automation does exactly what it's told, everywhere at once, so one logic error becomes a mass change. **Automation logic** must cope with bad input: an empty field, a missing file. **Guardrails** limit the damage when it doesn't:

- a **change limit**: stop if more than N things would change;
- a **dry run**: show what would change, and change nothing;
- an **approval step**: a person confirms before it acts;
- a **narrowed scope**: the job may touch only what it's for.

Choose by the failure: which one would have stopped it?

Other **considerations**: **complexity** (more parts, more ways to fail), **financial** cost (building and upkeep), **process engineering** (fix a manual process before automating it), **deployment** (test, then release in stages), and **process risks**: one machine or one person everything depends on is a **single point of failure**, and quick fixes nobody tidies become **technical debt**.

## Example

A school's timetable sync once copied a blank class list over 30 real ones, because the source file was empty. It now stops when the new list is less than half the size of the old one (a change limit), and runs on a second server too, so one server failing doesn't stop it.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The leaver job that disabled 140 accounts |
| 2 | The patch job that restarted backup-01 |
| 3 | The night ops-01's disk filled up |

Item 1: a change limit is the only right pick: it lets one or two through and stops 140, with nobody awake. A dry run is the tempting trap: it would have stopped that night, but it stops every night's real leavers too. An approval step needs someone awake, and a staff-only scope lets the 140 staff accounts through.

Item 2: a narrowed scope is the only right pick: a fixed list keeps the job off backup-01. An approval step is the tempting trap, but the board had approved the change; a limit of five lets four through, and a dry run helps only on the nights someone reads its list.

Item 3: a single point of failure is the only right pick: one machine stopped every job. Technical debt is the tempting trap, but no job was at fault; complexity and cost don't describe the night.
