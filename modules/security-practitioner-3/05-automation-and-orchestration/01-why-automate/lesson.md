+++
key = "why-automate"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """When booking's load stays above 80% for ten minutes, a job builds another cloud server from Sam's hardened template and adds it to booking's pool. When the load falls, the job removes it again.

Which use case is this?"""
hint = "ask what the job's effect is: what does it make, change or report?"

[[check.items.options]]
text = "desired state management: the template holds the approved settings"
why = "The template does hold approved settings, but nothing here compares a running server with them and puts drift back. The job's effect is new servers."

[[check.items.options]]
text = "resource provisioning: whole servers built, then removed, from a template"
correct = true
why = "The job's effect is infrastructure: whole servers built from a template when they're needed and torn down after. That's resource provisioning."

[[check.items.options]]
text = "anomaly detection: the job reacts to load that's out of the ordinary"
why = "A fixed threshold on load is a trigger, not a learned normal, and the job's effect is a server, not an alert."

[[check.items.options]]
text = "user provisioning: the new server gets its own service account and its access"
why = "User provisioning creates and removes people's accounts and access as they join, move and leave. Here the thing made is a server."

[[check.items]]
label = "Item 2"
question = """When the SIEM raises an alert, a job opens a case in the service desk's queue with the alert's details, assigns it to the analyst on call, and passes it to Tom if nobody has picked it up within 30 minutes.

Which use case is this?"""
hint = "the SIEM had already spotted something before this job started. What does the job itself do?"

[[check.items.options]]
text = "anomaly detection: it acts on the SIEM's alerts as soon as they fire"
why = "The detecting happened in the SIEM, before this job ran. This job's effect is a case that's opened, routed and escalated."

[[check.items.options]]
text = "user provisioning: it assigns the work to whoever is on call that night"
why = "Assigning work to a person isn't creating or changing their access."

[[check.items.options]]
text = "desired state management: every alert ends up handled the same way"
why = "Desired state is about a system's settings matching their approved values, not about how work is handed out."

[[check.items.options]]
text = "ticket management: cases opened, routed and escalated by the job alone"
correct = true
why = "Opening a case, routing it to the right person and escalating it when it waits too long is ticket management."

[[check.items]]
label = "Item 3"
question = """Tom is making the case to Margaret for Larkspur's automation, with a list of results from the last six months.

Which result is evidence of reduced downtime?"""
hint = "downtime is time something people need isn't working. Which result shortens that?"

[[check.items.options]]
text = "a bad patch on booking is now rolled back in 4 minutes, not an hour by hand"
correct = true
why = "Booking was broken for 4 minutes instead of an hour: the outage itself is shorter. That's reduced downtime."

[[check.items.options]]
text = "analysts spend six fewer hours a week typing account changes into three systems"
why = "That's efficiency (time saved), and the hours freed for harder work are a productivity gain. Nothing was down."

[[check.items.options]]
text = "every booking server matched the approved baseline at each audit this year"
why = "That's enforcing baselines: the settings stay where they were approved."

[[check.items.options]]
text = "the playbooks are revised after each month's review of the runs that failed"
why = "That's continuous improvement: each round of results makes the next run better."
+++
# Why automate

## Concept

Automation runs a security task the same way every time, at any hour. Five **use cases**:

- **user provisioning**: creating, changing and removing people's accounts and access as they join, move and leave;
- **resource provisioning**: building servers, storage and networks from a template, and removing them;
- **desired state management**: checking systems against their approved settings and putting back what has drifted;
- **anomaly detection**: comparing activity with what's normal and flagging what stands out;
- **ticket management**: opening, routing and escalating tickets, and closing them when the work is done.

Name the use case by the job's **effect**: what it makes, changes or reports.

The **intended outcomes**: **efficiency** (time saved), **productivity** (people freed for harder work), **enforcing baselines**, **reduced downtime** (shorter outages), **increased proactivity** (problems found before anyone reports them) and **continuous improvement** (each run's results improve the next).

## Example

A local council's script builds a new library branch's file share, its folders and its backups from a template in ten minutes, where it used to take a day by hand. Its effect is new infrastructure, so it's resource provisioning, and the day saved is efficiency.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The job that adds booking servers under load |
| 2 | The job that handles each SIEM alert's case |
| 3 | Which result shows reduced downtime |

Item 1: resource provisioning is the only right pick: the job's effect is whole servers. Desired state management is the tempting trap (the template holds approved settings), but nothing compares a running server with them.

Item 2: ticket management is the only right pick: the job opens, routes and escalates a case. Anomaly detection is the tempting trap, but the SIEM did the detecting before the job ran.

Item 3: the 4-minute rollback is the only right pick: the outage itself is shorter. The six hours saved are efficiency and productivity, the clean audits enforce baselines, and the revised playbooks are continuous improvement.
