+++
key = "what-to-monitor"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Each depot's cold-room controllers run the maker's firmware, which takes no extra software. They sit on a segment of their own behind the jump host, which staff and mon-01, the monitoring server, reach from the office network. mon-01 already collects their temperature readings every minute.

Tom wants to know within minutes when a controller stops answering or one of its settings changes. Which monitoring fits?"""
hint = "the firmware rules one way out, and the segment is guarded, not cut off. What can still ask the controllers for their state?"

[[check.items.options]]
text = "an agent on each controller, sending its status and settings to mon-01"
why = "An agent is software installed on the device, and the controllers' firmware takes no extra software."

[[check.items.options]]
text = "agentless: mon-01 polls each controller's status and settings, through the jump host"
correct = true
why = "Agentless monitoring installs nothing: mon-01 already reaches the controllers through the jump host, so it can ask each one for its state every few minutes."

[[check.items.options]]
text = "none over the network: the segment is closed off, so Ben checks each controller on his rounds"
why = "The segment is guarded by the jump host, not air-gapped: mon-01 reaches it every minute already."

[[check.items.options]]
text = "the jump host's sign-in log only, since every change to a controller passes through it"
why = "The sign-in log shows who connected, not a controller that has stopped answering or a setting that changed by itself."

[[check.items]]
label = "Item 2"
question = """The Geelong depot's fire panel is wired only to its alarms and sprinklers. It has no network port and no radio, only a service port that Ben plugs his laptop into once a month.

Hollin Pharma's auditors ask how the panel's fault log is watched. What is the honest answer?"""
hint = "work out what can reach the panel at all, then which of the four ways could ever get its log out."

[[check.items.options]]
text = "an agent on the panel, which sends the fault log to mon-01 whenever it can"
why = "An agent keeps working when it's offline, but it still needs a network to send through eventually, and the panel never has one."

[[check.items.options]]
text = "agentless: mon-01 polls the panel's status every five minutes"
why = "Polling needs a network path to the panel, and there isn't one."

[[check.items.options]]
text = "through the jump host, the way mon-01 reaches the cold-room controllers"
why = "The jump host guards a network segment; the panel isn't on any network."

[[check.items.options]]
text = "not over the network: its fault log is read on site, on a schedule"
correct = true
why = "An air-gapped device can't be monitored over the network either way, so it's checked in person, on a schedule, and the check is recorded."

[[check.items]]
label = "Item 3"
question = """Larkspur's 30 managers' laptops spend most nights at home or in hotels. They sign in to the office VPN only now and then, sometimes not for weeks.

Tom wants each laptop's antivirus status and disk encryption checked every day, wherever it is. Which monitoring fits?"""
hint = "most days the laptops are nowhere near Larkspur's network. Which way still reports from wherever they are?"

[[check.items.options]]
text = "agentless: mon-01 scans the VPN's address range for laptops every morning"
why = "A scan only finds the laptops connected to the VPN at that moment, and some aren't for weeks."

[[check.items.options]]
text = "none over the network: each laptop is checked when it comes in for repair"
why = "That leaves months between checks; the laptops can report on their own."

[[check.items.options]]
text = "an agent on each laptop, reporting its status whenever it's online"
correct = true
why = "An agent runs on the laptop itself, so it checks every day wherever the laptop is, and reports over any internet connection, VPN or not."

[[check.items.options]]
text = "the VPN gateway's sign-in log, which shows each laptop that connects"
why = "The log shows which laptops connected, not whether their antivirus runs or their disk is encrypted."
+++
# What to monitor

## Concept

Monitoring covers three kinds of **computing resources**:

- **systems**: servers, PCs and devices (disk, memory, sign-ins, running services);
- **applications**: the software on them (errors, response times, failed bookings);
- **infrastructure**: what joins them (routers, switches, firewalls, links).

Each source reaches the monitoring tools one of two ways:

- an **agent** is software installed on the device. It collects data there, keeps working off the network and reports when it's back. Antivirus and DLP tools on PCs report this way.
- **agentless** monitoring installs nothing: a central server polls the device over the network, or the device sends its own logs.

A device no network reaches can't be monitored either way: it's checked in person, on a schedule.

A reading means little alone. A **benchmark** (a published hardening guide, or Larkspur's approved baseline) is the yardstick settings are compared against.

## Example

A vet clinic's laptops go out on farm visits for days, so each runs an agent that reports when it's back online. The clinic's printer takes no software, so the clinic's server polls it agentlessly for its status.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The cold-room controllers behind the jump host |
| 2 | Geelong's air-gapped fire panel |
| 3 | Managers' laptops away from the office |

Item 1: agentless polling through the jump host is the only right pick. The firmware takes no agent, and the segment is guarded, not air-gapped, so "none over the network" is the tempting trap; the jump host's sign-in log misses a controller that stops answering.

Item 2: checking on site, on a schedule, is the only right pick: nothing reaches the panel. An agent is the tempting trap (agents work offline, but still need a network to report through); polling and the jump host need a network path too.

Item 3: an agent on each laptop is the only right pick. Agentless scanning of the VPN range is the tempting trap: it misses every laptop that isn't connected that morning. Repair-time checks and the VPN log don't check the settings daily.
