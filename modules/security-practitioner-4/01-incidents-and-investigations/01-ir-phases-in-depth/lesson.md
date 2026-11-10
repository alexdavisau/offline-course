+++
key = "ir-phases-in-depth"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The intrusion prevention system flags `bkg-02`, a booking server: every few minutes it calls an address listed for command-and-control. Sam changes the server's cloud firewall so it can talk only to the forensic workstation, and leaves it running with the malware still on it.

Which phase is Sam's change?"""
hint = "the malware is still there afterwards, so nothing has been removed. What has changed is what the server can reach."

[[check.items.options]]
text = "investigation: the machine is kept running for examination"
why = "Keeping it running helps the investigation, but the change itself is about what the server can reach, not about examining it."

[[check.items.options]]
text = "containment: the server can reach nothing else from now on"
correct = true
why = "Cutting the server off from everything but the forensic workstation stops the malware spreading or calling out, without removing it or destroying evidence: containment."

[[check.items.options]]
text = "eradication: the malicious code can no longer do any harm at all"
why = "Eradication removes the cause. The malware is still on the server, just cut off."

[[check.items.options]]
text = "identification: the intrusion alert is what started it all"
why = "The alert was identification, and it came first. Sam's change is the next step."

[[check.items]]
label = "Item 2"
question = """Three days later Sam deletes the contained `bkg-02` and builds a fresh one from the gold image, so none of the old disk survives. He also resets the password of every service account the old server used. Nothing is back in service yet.

Which phase are the rebuild and the resets?"""
hint = "nothing is serving bookings yet. Has the cause been removed, or the service brought back?"

[[check.items.options]]
text = "recovery: a fresh server is built and ready for service"
why = "Recovery brings the service back and watches it. Nothing is serving bookings yet: the rebuild and the resets remove the cause first."

[[check.items.options]]
text = "containment: the old server can no longer reach anything"
why = "Containment came earlier, when Sam cut the old server off. Deleting it and resetting the passwords goes further: it removes the cause."

[[check.items.options]]
text = "eradication: the malware and any stolen passwords are gone"
correct = true
why = "A gold-image rebuild leaves none of the malware, and the resets make any password the attacker took useless. Removing the cause is eradication."

[[check.items.options]]
text = "post-incident activity, since the attacker is now locked out"
why = "Post-incident activity comes after recovery, once the service is back. This is still the response."

[[check.items]]
label = "Item 3"
question = """Days on, the team knows the malware arrived in a lookalike library pulled into a booking build. Tom asks why the build accepted it: the dependency scanner was off. Why was it off? Someone disabled it in March to speed up builds. Why did nobody notice? Disabling it needed no approval. He stops there, at a gap the team can close.

What is Tom doing?"""
hint = "he's not reviewing how the response went; he keeps asking why until there's something to fix."

[[check.items.options]]
text = "root cause analysis"
correct = true
why = "Asking why, again and again, until you reach the underlying cause that can be fixed is root cause analysis. Here it's an unapproved change, not the library."

[[check.items.options]]
text = "a lessons-learned review"
why = "A lessons-learned review looks at how the response went: what worked, what didn't. Tom is tracing the cause of the incident itself."

[[check.items.options]]
text = "the investigation"
why = "The investigation found how the malware got in. Tom is asking why the defences let it, which comes after."

[[check.items.options]]
text = "writing the post-incident report"
why = "The report records the findings, Tom's among them, once the analysis is done."
+++
# Incident response, phase by phase

## Concept

This part assumes Security practitioner, parts 1 to 3. **Responding to an incident**, in Security basics, gave four stages. The exam names more phases:

1. **Preparation**: playbooks, roles, training and testing.
2. **Identification**: an alert, or an internal or external **advisory**, shows something's wrong.
3. **Investigation**: what happened, how far it reaches, and how, worked out by **digital forensics** on the evidence.
4. **Containment**: cut it off (**quarantine**), keeping the evidence.
5. **Negotiation**: any contact with the attacker, decided with legal advice.
6. **Eradication** removes the cause (rebuild, patch, reset passwords); **recovery** brings the service back and watches it.
7. **Notification**: tell whoever must be told.
8. **Post-incident**: a **lessons-learned** review of the response, **root cause analysis** (asking why until you reach a cause you can fix), and the **post-incident report** (PIR).

Containing isn't removing: a contained machine still has its malware.

## Example

A dental practice's front-desk PC starts sending spam. The IT contractor unplugs its network cable (containment), wipes and reinstalls it (eradication), puts the appointments back and watches its mail for a week (recovery). Then she asks why its antivirus had lapsed, and why nobody was told (root cause analysis).

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Cutting off a server that still has its malware |
| 2 | A rebuild and password resets, before the service is back |
| 3 | Asking why until there's a gap to close |

Item 1: containment is the only right pick. Investigation is the tempting trap: the server stays up to be examined, but the change limits what it can reach. Eradication would remove the malware; identification was the alert.

Item 2: eradication is the only right pick. Recovery is the tempting trap, but nothing is back in service yet; containment came earlier, and post-incident comes once the service is back.

Item 3: root cause analysis is the only right pick. A lessons-learned review is the tempting trap, but it looks at how the response went; the investigation found how it got in, and the report comes after.
