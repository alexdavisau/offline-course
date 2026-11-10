+++
key = "monitoring-activities"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Sam has the published hardening benchmark for the operating system booking's three servers run, as a 300-page document: one numbered setting per page. Hollin Pharma's auditors want proof every month that each server still meets it, setting by setting, with a score.

Checking 300 pages by hand takes Sam two days a server. What lets a tool do the check?"""
hint = "the yardstick already exists. What turns a document people read into one a scanner can test settings against?"

[[check.items.options]]
text = "log aggregation: each server's logs sent to the SIEM, where its settings can be searched"
why = "Logs record events, not every setting's current value, and searching them doesn't score a server against the benchmark."

[[check.items.options]]
text = "the benchmark's SCAP content, loaded into the scanner and run against each server"
correct = true
why = "SCAP writes the benchmark's checks in a standard machine-readable form, so a scanner can test every setting on every server and score the result."

[[check.items.options]]
text = "the benchmark itself, printed and ticked off for each server on the first Monday of each month"
why = "The benchmark is the right yardstick, but on paper it's still Sam's two days a server: nothing automates it."

[[check.items.options]]
text = "alerting: a SIEM rule that fires whenever a booking server's settings change"
why = "An alert on change says something moved, not whether each setting meets the benchmark, and gives no score."

[[check.items]]
label = "Item 2"
question = """The five depot firewalls each keep their own log. Last week an outside address probed all five depots in one night, and tracing it took Tom an afternoon of signing in to each firewall and searching its log by hand.

Which activity would have made that a single search?"""
hint = "the logs exist and nothing was lost. The problem is where they are."

[[check.items.options]]
text = "archiving: each firewall's log copied to cheaper storage at the end of the day"
why = "Archives keep old logs for retention; they don't bring five live logs together to search."

[[check.items.options]]
text = "reporting: a weekly summary of the addresses each firewall blocked"
why = "A weekly summary comes too late, and still lists each firewall on its own."

[[check.items.options]]
text = "scanning the five firewalls for weak settings every night"
why = "Scanning finds weak settings; it doesn't collect logs."

[[check.items.options]]
text = "log aggregation: all five firewalls send their logs to the SIEM"
correct = true
why = "With every log collected in one place, one search covers all five firewalls, and the SIEM can correlate the night's probes as one event."

[[check.items]]
label = "Item 3"
question = """Larkspur's SIEM keeps 90 days of logs searchable, then deletes them. Rosa's contract with Hollin Pharma lets its auditors ask for any sign-in line from the last two years, from any system holding Hollin's data, exactly as it was written.

What should Larkspur add?"""
hint = "the logs are already collected and searchable for 90 days. What happens to them after that, and who could change them?"

[[check.items.options]]
text = "archiving: each log moved to write-once storage when the SIEM's 90 days end"
correct = true
why = "Archiving keeps older logs, outside the SIEM, for as long as retention needs, on storage that stops anyone changing them."

[[check.items.options]]
text = "a dashboard showing two years of sign-ins to Hollin's systems, updated live"
why = "A dashboard shows readings; it doesn't keep the logs themselves, unchanged, for two years."

[[check.items.options]]
text = "a report every quarter summarising the sign-ins to Hollin's systems"
why = "A summary isn't the logs: an investigator or auditor needs the lines themselves."

[[check.items.options]]
text = "log aggregation: the sign-in logs of every system holding Hollin's data sent to the SIEM"
why = "They're collected already; the SIEM still deletes them after 90 days."
+++
# Monitoring activities

## Concept

Monitoring is a cycle of **activities**:

- **log aggregation**: collecting logs from every source in one place, usually a **SIEM** (Security basics), so they're searched and correlated together;
- **alerting**: rules raise **automated alerts** when a pattern appears;
- **scanning**: **vulnerability scanners** check systems for flaws and weak settings on a schedule;
- **archiving**: keeping older logs, outside the SIEM, protected from change, as long as retention or an audit needs;
- **reporting**: summaries for managers and auditors; a **dashboard** is the live view analysts watch;
- **alert tuning**: adjusting rules so alerts stay worth reading (**Tuning alerts**).

**SCAP** (Security Content Automation Protocol) writes checklists, such as a benchmark's settings, in a standard machine-readable form, so a scanner can test every server against them and score it.

**Orchestration** joins the tools up, so one alert can open a ticket and gather evidence by itself.

## Example

A local council's SIEM collects the logs of its 40 servers (log aggregation) and alerts when an account fails to sign in 20 times in a minute (alerting). Each night its scanner runs the SCAP version of the council's server benchmark and scores every server (scanning against a benchmark); each month a report shows the scores to the IT manager (reporting).

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Testing three servers against a 300-page benchmark |
| 2 | One outside address in five firewalls' logs |
| 3 | Keeping Hollin's sign-in logs for two years |

Item 1: the benchmark's SCAP content in the scanner is the only right pick. The printed benchmark is the tempting trap: the right yardstick, but nothing automated. Log aggregation and an alert on change don't score settings.

Item 2: log aggregation into the SIEM is the only right pick. Archiving is the tempting trap: it keeps old logs, not one searchable store. Reporting is weekly and per firewall; scanning finds weak settings.

Item 3: archiving to write-once storage is the only right pick. Aggregation is the tempting trap: the logs are collected already, but deleted at 90 days. A dashboard and a report don't keep the logs themselves.
