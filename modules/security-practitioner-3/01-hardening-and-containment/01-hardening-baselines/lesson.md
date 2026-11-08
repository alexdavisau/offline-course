+++
key = "hardening-baselines"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Sam runs a benchmark scan on the server that drives the depots' label printers. One check fails: **root may sign in over SSH**.

The printer maker's support tool signs in as root every night to collect fault reports, and the maker won't change it. Turning root sign-in off would stop the reports, and with them the maker's support.

What should Sam do?"""
hint = "the check stays failed whichever way the scan is set. What makes the risk known, approved and smaller?"

[[check.items.options]]
text = "mark the check \"not applicable\" in the scanner, so the score is clean"
why = "The risk is still there, now hidden from the next person who reads the report."

[[check.items.options]]
text = "turn root sign-in off anyway: the benchmark outranks the maker"
why = "That breaks the support the server depends on. A benchmark is a measure to work from, not an order to break the business."

[[check.items.options]]
text = "an approved exception: root only from the maker's address, with a key"
correct = true
why = "A documented, approved deviation keeps the risk visible, and the limits are a compensating control that shrinks it."

[[check.items.options]]
text = "switch the scan to the benchmark's stricter level, which leaves out that check"
why = "Stricter levels add checks rather than drop them, and changing the measure doesn't change the server."

[[check.items]]
label = "Item 2"
question = """Larkspur's standard image for the dock PCs comes with three extras: a **print-sharing service**, a **remote-desktop service** and a **games bundle**.

Dock staff print labels to one network label printer, which each PC sends to directly. Nobody connects to a dock PC remotely.

Which change fits the hardening Concept?"""
hint = "printing to a printer and sharing one are different jobs. Which does a dock PC do?"

[[check.items.options]]
text = "remove all three: a PC printing to a network printer shares nothing"
correct = true
why = "Least functionality: none of the three is part of a dock PC's job, and printing straight to a network printer needs no sharing service."

[[check.items.options]]
text = "remove the games and remote desktop, and keep print sharing for the labels"
why = "Print sharing lets other computers print through this PC: a server's job. The dock PCs only send to the printer."

[[check.items.options]]
text = "keep all three, and block their ports with each PC's own firewall"
why = "Blocked software is still installed, still needs patching, and is one firewall change away from use."

[[check.items.options]]
text = "keep all three, and patch them every month with the rest of the image"
why = "Patching keeps known flaws out of software the PCs never use. Removing it means nothing to patch."
+++
# Hardening to a benchmark

## Concept

This module builds on **Security practitioner**, parts 1 and 2, and through them on Security basics and the Shell, Regex, Python and SQL chapters part 1 names. Their ideas aren't taught again.

Security basics' **secure baseline** said what hardening is. Two ideas make it measurable:

- **Least functionality**: a system does its job and nothing else. What the job doesn't need (software, services, ports, accounts) is removed, not just turned off.
- A **benchmark** is a published hardening guide with numbered checks for one kind of system, such as the CIS Benchmarks for an operating system or a browser. Scanners score a system against it.

A check the business can't meet becomes a **documented exception**: approved, with a compensating control, never hidden.

Every kind of system gets hardened: servers, workstations, phones, switches and routers, cloud accounts, and embedded devices, which often can't take an agent and are walled off instead.

## Example

A school's library PCs fail one benchmark check: a guest account that nobody remembers adding is still enabled. The PCs are used only by signed-in students.

The IT officer **deletes the guest account** rather than disabling it: an account the job doesn't need is removed, so it can't be turned back on by mistake. The next scan passes the check.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A benchmark check the business can't meet |
| 2 | Least functionality on a standard image |

Item 1: an approved exception, with root allowed only from the maker's address and only with a key, is the only right pick: the deviation is recorded and approved, and the limits are a compensating control. Marking the check "not applicable" is the tempting trap (it hides the risk); turning root sign-in off breaks the business; a stricter level adds checks rather than dropping them.

Item 2: removing all three is the only right pick: printing straight to a network printer needs no print-sharing service. Keeping print sharing "for the labels" is the tempting trap (sharing lets other computers print through this PC); blocking ports and patching both leave unused software installed.
